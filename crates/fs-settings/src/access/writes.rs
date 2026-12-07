//! The writes of a [`Surface`]: values and named profiles, for the person only.
//!
//! Pattern: Proxy - each method asks `refuse_profile_write` with the context of the connection before [`crate::Settings`]
//! is touched; a view built without a context writes only for [`Actor::Person`].

use fs_interfaces::object::refuse_profile_write;
use fs_types::coded::Coded;

use super::{Actor, Surface};
use crate::codes::{SettingCode, keys};
use crate::layer::Target;
use crate::names::SettingKey;
use crate::settings::Change;
use crate::value::Value;

impl Surface<'_> {
    /// A person outside a run; `what` names the thing in the refusal.
    fn may_write(&self, what: &str) -> Result<(), Coded<SettingCode>> {
        let connection = self.who.as_ref().map(refuse_profile_write);
        if self.actor != Actor::Person || connection.is_some_and(|r| r.is_err()) {
            return Err(Coded::new(SettingCode::NoRight).with_text(keys::KEY, what));
        }
        Ok(())
    }

    /// [`Settings::save`] for the actor.
    ///
    /// # Errors
    /// As [`Settings::save`]; `not-declared` for a human-only key and a bot; `no-right` for every bot and every run:
    /// nothing is written then.
    pub fn save(
        &self,
        key: &SettingKey,
        value: Option<&Value>,
        target: Target,
    ) -> Result<Vec<Change>, Coded<SettingCode>> {
        if !self.sees(key) {
            return Err(Self::not_found(key));
        }
        self.may_write(key.as_str())?;
        self.settings.save(key, value, target)
    }

    /// [`Settings::create_profile`] for the person only.
    ///
    /// # Errors
    /// `no-right`; as there.
    pub fn create_profile(&self, name: &str) -> Result<Vec<Change>, Coded<SettingCode>> {
        self.may_write(name)?;
        self.settings.create_profile(name)
    }

    /// [`Settings::switch_profile`] for the person only: a run never picks the profile.
    ///
    /// # Errors
    /// `no-right`; as there.
    pub fn switch_profile(&self, name: Option<&str>) -> Result<Vec<Change>, Coded<SettingCode>> {
        self.may_write(name.unwrap_or(""))?;
        self.settings.switch_profile(name)
    }

    /// [`Settings::rename_profile`] for the person only.
    ///
    /// # Errors
    /// `no-right`; as there.
    pub fn rename_profile(&self, old: &str, new: &str) -> Result<Vec<Change>, Coded<SettingCode>> {
        self.may_write(old)?;
        self.settings.rename_profile(old, new)
    }

    /// [`Settings::delete_profile`] for the person only.
    ///
    /// # Errors
    /// `no-right`; as there.
    pub fn delete_profile(&self, name: &str) -> Result<Vec<Change>, Coded<SettingCode>> {
        self.may_write(name)?;
        self.settings.delete_profile(name)
    }
}
