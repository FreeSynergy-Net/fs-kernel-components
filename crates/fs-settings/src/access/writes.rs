//! The writes of a [`Surface`]: values and named profiles, for the person only.
//!
//! Pattern: Proxy - each method asks the view's right to write, fixed by its constructor, before [`crate::Settings`] is
//! touched: [`Surface::own`] writes, [`Surface::of`] writes where `refuse_profile_write` allows, [`Surface::new`] never.

use fs_types::coded::Coded;

use super::Surface;
use crate::codes::{SettingCode, keys};
use crate::layer::Target;
use crate::names::SettingKey;
use crate::settings::Change;
use crate::value::Value;

impl Surface<'_> {
    /// `what` names the thing in the refusal.
    fn may_write(&self, what: &str) -> Result<(), Coded<SettingCode>> {
        if !self.writes {
            return Err(Coded::new(SettingCode::NoRight).with_text(keys::KEY, what));
        }
        Ok(())
    }

    /// [`Settings::save`] for the actor.
    ///
    /// # Errors
    /// As [`Settings::save`]; `not-declared` for a human-only key and a bot; `no-right` for every bot, every run and every claimed actor:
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
