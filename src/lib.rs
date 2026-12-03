// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-systemd-homed: systemd homed component model.
//!
//! Real implementation: homeds, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Homed {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemdHomedError {
    EmptyHomedName,
    DuplicateHomed(String),
    EmptyEventSubject,
}

impl fmt::Display for SystemdHomedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHomedName => write!(f, "homed name must not be empty"),
            Self::DuplicateHomed(id) => write!(f, "duplicate homed {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for SystemdHomedError {}

pub struct SystemdHomed {
    pub name: String,
    homeds: BTreeMap<String, Homed>,
    events: BTreeMap<String, Event>,
}

impl SystemdHomed {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            homeds: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_homed(&mut self, item: Homed) -> Result<(), SystemdHomedError> {
        if item.name.trim().is_empty() {
            return Err(SystemdHomedError::EmptyHomedName);
        }
        let id = item.id.clone();
        if self.homeds.contains_key(&id) {
            return Err(SystemdHomedError::DuplicateHomed(id.clone()));
        }
        self.homeds.insert(id, item);
        Ok(())
    }

    pub fn homed_count(&self) -> usize {
        self.homeds.len()
    }

    pub fn get_homed(&self, id: &str) -> Option<&Homed> {
        self.homeds.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), SystemdHomedError> {
        if event.subject.trim().is_empty() {
            return Err(SystemdHomedError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_homed(id: &str, name: &str) -> Homed {
        Homed {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = SystemdHomed::new("SystemdHomed");
        assert_eq!(m.name, "SystemdHomed");
        assert_eq!(m.homed_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_homed() {
        let mut m = SystemdHomed::new("SystemdHomed");
        m.add_homed(sample_homed("a1", "Alpha")).unwrap();
        assert_eq!(m.homed_count(), 1);
        assert!(m.get_homed("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = SystemdHomed::new("SystemdHomed");
        assert!(m.add_homed(sample_homed("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = SystemdHomed::new("SystemdHomed");
        m.add_homed(sample_homed("x", "One")).unwrap();
        assert!(m.add_homed(sample_homed("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = SystemdHomed::new("SystemdHomed");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
