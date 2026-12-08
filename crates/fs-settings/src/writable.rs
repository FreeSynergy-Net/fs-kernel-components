//! The permission object of a write, the one place the write rules are chained, and the ways that make and take it.
//!
//! Pattern: Typestate (token).
//!
//! A write cannot be made without the token: it has no public constructor,
//!
//! ```compile_fail,E0451
//! use fs_settings::{SettingKey, Writable, WriteScope};
//! fn forge(key: SettingKey) -> Writable {
//!     Writable { key, scope: WriteScope::Global, settled: todo!(), seal: todo!() }
//! }
//! ```
//!
//! and it is used up by the write:
//!
//! ```compile_fail,E0382
//! use fs_settings::{Settings, Writable};
//! fn twice(settings: &Settings, go: Writable) {
//!     let _ = settings.save_writable(go);
//!     let _ = settings.save_writable(go);
//! }
//! ```
//!
//! (the same use once compiles):
//!
//! ```no_run
//! use fs_settings::{Settings, Writable};
//! fn once(settings: &Settings, go: Writable) {
//!     let _ = settings.save_writable(go);
//! }
//! ```

use std::sync::Arc;

use fs_kernel_decision::{Decide, Reasons, Ruling};
use fs_types::coded::Coded;
use fs_types::value_kind::Written;

use crate::access::Surface;
use crate::codes::{SettingCode, keys};
use crate::layer::{Scope, Target};
use crate::names::SettingKey;
use crate::setting_why::{DOES_NOT_FIT, NoRight, Refusing, SettingWhy};
use crate::settings::{Change, Settings, active_id};
use crate::value::{Raw, Value};
use crate::write_ask::{NewValue, WriteAsk, WriteScope};
use crate::write_rules::{Fit, FitsKind, LockHolds, ProgramMayOverride};

/// Pattern: Value Object – the checked change a write carries out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Settled {
    /// This stored value (it reads back through the declared kind).
    Set(Raw),
    /// Follow the layer below again.
    Reset,
}

impl Settled {
    /// What the store is told: a value, or remove.
    fn raw(&self) -> Option<&Raw> {
        match self {
            Self::Set(raw) => Some(raw),
            Self::Reset => None,
        }
    }
}

impl Raw {
    /// The text a person would have typed for this primitive.
    pub(crate) fn written(&self) -> Written {
        match self {
            Self::Bool(b) => Written::new(&b.to_string()),
            Self::Int(n) => Written::new(&n.to_string()),
            Self::Str(s) => Written::new(s),
        }
    }
}

/// Pattern: Typestate (token) – this ONE change of this key in this scope may be written. Made only by
/// [`Surface::writable`]; not `Clone`, not `Default`, no public constructor, consumed by the write.
#[must_use = "the go-ahead is what the write takes"]
#[derive(Debug)]
pub struct Writable {
    key: SettingKey,
    scope: WriteScope,
    settled: Settled,
    /// The handle that granted it: no other one takes it.
    seal: Arc<()>,
}

impl Writable {
    /// The key that may be written.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        &self.key
    }

    /// The scope it may be written in.
    #[must_use]
    pub fn scope(&self) -> &WriteScope {
        &self.scope
    }
}

/// One rule's answer in the shape the chain collects.
fn kept<Y: Into<Fit>, N: Refusing + 'static>(
    ruling: Ruling<Y, N>,
    key: &SettingKey,
) -> Ruling<Fit, Reasons<SettingWhy>> {
    ruling
        .map_yes(Into::into)
        .map_no(|no| Reasons::one(SettingWhy::about(no, key)))
}

impl Surface<'_> {
    /// The chain. First the door facts, which no rule can turn into a yes: a key this actor does not see is `Nothing`;
    /// a view that may not write, or a scope naming ANOTHER program, is `NoRight`. Then [`LockHolds`],
    /// [`ProgramMayOverride`] and [`FitsKind`], all of them asked, every reason kept.
    fn ruled(&self, ask: &WriteAsk<'_>) -> Ruling<Fit, Reasons<SettingWhy>> {
        let key = ask.key();
        let Some(declared) = self.settings.catalog().get(key).filter(|d| self.shows(d)) else {
            return Ruling::Nothing;
        };
        let foreign = ask
            .scope()
            .program()
            .is_some_and(|p| p != self.settings.program());
        if !self.writes || foreign {
            return Ruling::No(Reasons::one(SettingWhy::about(NoRight, key)));
        }
        // read FRESH from the store: a lock or a rule may be newer than the last refresh
        let instance = self.settings.store.instance();
        let rules = self.settings.store.program_rules();
        kept(LockHolds::new(&instance).decide(ask), key)
            .and_keeping(
                kept(ProgramMayOverride::new(&rules, declared).decide(ask), key),
                Fit::and,
            )
            .and_keeping(
                kept(FitsKind::new(&declared.kind).decide(ask), key),
                Fit::and,
            )
    }

    /// The element state of `key` in `scope`; nothing to write. Asks the one chain of [`Self::writable`].
    pub fn editable(
        &self,
        key: &SettingKey,
        scope: &WriteScope,
    ) -> Ruling<(), Reasons<SettingWhy>> {
        self.ruled(&WriteAsk::state(key, scope)).map_yes(|_| ())
    }

    /// THE one way to a [`Writable`]. A yes carries the only thing a write accepts. A state ask answers like
    /// [`Self::editable`], but is never `Yes`: `Nothing`.
    pub fn writable(&self, ask: &WriteAsk<'_>) -> Ruling<Writable, Reasons<SettingWhy>> {
        match self.ruled(ask) {
            Ruling::Yes(fit) => match fit.settled() {
                Some(settled) => Ruling::Yes(Writable {
                    key: ask.key().clone(),
                    scope: ask.scope().clone(),
                    settled,
                    seal: Arc::clone(&self.settings.seal),
                }),
                None => Ruling::Nothing,
            },
            Ruling::No(reasons) => Ruling::No(reasons),
            Ruling::Nothing => Ruling::Nothing,
            Ruling::NotYet(pending) => Ruling::NotYet(pending),
        }
    }

    /// Writes exactly the token's key, scope and checked value. Takes over the name `save` when the old
    /// [`Self::save`] is gone.
    ///
    /// # Errors
    /// `not-declared` or `no-right` when THIS view does not see or may not write the key (a token of another view of
    /// the same handle gives no right); else as [`Settings::save_writable`].
    pub fn save_writable(&self, go: Writable) -> Result<Vec<Change>, Coded<SettingCode>> {
        if !self.sees(go.key()) {
            return Err(Self::not_found(go.key()));
        }
        self.may_write(go.key().as_str())?;
        self.settings.save_writable(go)
    }

    /// The old way to save, a facade over [`Self::writable`] and [`Self::save_writable`]: `value` (`None` = reset) with
    /// one of the two buttons. [`Target::AllPrograms`] is [`WriteScope::Global`] and passes the same chain.
    ///
    /// # Errors
    /// `not-declared` (also: human-only and a bot); `no-right` (every bot, run and claimed actor); `locked`;
    /// `global-only`; the kind's own code when `value` does not fit; the store's codes. Nothing changed then.
    pub fn save(
        &self,
        key: &SettingKey,
        value: Option<&Value>,
        target: Target,
    ) -> Result<Vec<Change>, Coded<SettingCode>> {
        let scope = target.scope(self.settings.program());
        let layer = scope.layer(active_id(&self.settings.store.index().0));
        // the old duty on top of the chain: a typed value fits as the type it is (a text is no yes/no)
        let typed = match (value, self.settings.catalog().get(key)) {
            (Some(v), Some(d)) => d.kind.read(key, layer, &v.to_raw()).map(|_| ()),
            _ => Ok(()),
        };
        let written = value.map(|v| v.to_raw().written());
        let change = written.as_ref().map_or(NewValue::Reset, NewValue::Set);
        match self.writable(&WriteAsk::change(key, &scope, change)) {
            Ruling::Yes(go) => {
                typed?;
                self.save_writable(go)
            }
            Ruling::No(reasons) => {
                // the first reason in the order of the chain
                let first = reasons.iter().next();
                Err(match first {
                    Some(why) if why.code_is_misfit() => typed
                        .err()
                        .unwrap_or_else(|| why.refusal(key).with_text(keys::LAYER, layer.as_str())),
                    Some(why) => why.refusal(key),
                    None => NoRight.refusal(key),
                })
            }
            Ruling::Nothing | Ruling::NotYet(_) => Err(Self::not_found(key)),
        }
    }
}

impl SettingWhy {
    /// Whether the value did not fit (the old save paths answer with the kind's own code then).
    fn code_is_misfit(&self) -> bool {
        fs_kernel_decision::Why::code(self) == DOES_NOT_FIT
    }
}

impl Settings {
    /// Writes exactly the token's key, scope and checked value into the ACTIVE profile. The token is no lease: the lock
    /// and the program rule are asked again, and the store refuses a lock inside its own one-writer step.
    /// [`WriteScope::Global`] writes the general part and removes this program's own value of the key.
    ///
    /// Takes over the name `save` when the old [`Settings::save`] is gone.
    ///
    /// # Errors
    /// `no-right` for a token of another handle; `locked`; `global-only`; the store's `write-failed`/`no-folder`.
    /// Nothing changed then.
    pub fn save_writable(&self, go: Writable) -> Result<Vec<Change>, Coded<SettingCode>> {
        let Writable {
            key,
            scope,
            settled,
            seal,
        } = go;
        if !Arc::ptr_eq(&seal, &self.seal) {
            return Err(NoRight.refusal(&key));
        }
        let Some(d) = self.catalog().get(&key) else {
            return Err(Surface::not_found(&key));
        };
        let ask = WriteAsk::state(&key, &scope);
        if let Ruling::No(locked) = LockHolds::new(&self.store.instance()).decide(&ask) {
            return Err(locked.refusal(&key));
        }
        let rules = self.store.program_rules();
        if let Ruling::No(global) = ProgramMayOverride::new(&rules, d).decide(&ask) {
            return Err(global.refusal(&key));
        }
        let id = active_id(&self.store.index().0);
        let own = Scope::Program(self.program.clone());
        match scope.program() {
            Some(_) => self.store.write(&own, d.place, id, &key, settled.raw())?,
            None => {
                self.store
                    .write(&Scope::General, d.place, id, &key, settled.raw())?;
                self.store.write(&own, d.place, id, &key, None)?;
            }
        }
        Ok(self.refresh())
    }

    /// The old way to save: [`Surface::save`] of the person's own view ([`Surface::own`]).
    ///
    /// # Errors
    /// As [`Surface::save`].
    pub fn save(
        &self,
        key: &SettingKey,
        value: Option<&Value>,
        target: Target,
    ) -> Result<Vec<Change>, Coded<SettingCode>> {
        Surface::own(self).save(key, value, target)
    }
}
