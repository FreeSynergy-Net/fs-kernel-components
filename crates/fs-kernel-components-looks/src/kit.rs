//! The conformance kit of the looks of one kind: every kind runs it over its registry.
//!
//! Pattern: Template method (the same checks for every kind, the sample value is the kind's).

use fs_kernel_types::CheckedName;

use crate::LookRegistry;

/// Checks a registry; panics with a clear message when a rule is broken.
///
/// Rules: the default look is in the list; every name resolves to a look of that name without a notice; a word nobody knows (also one in a
/// wrong spelling) gives the default look and says so; a blank word does the same; `show` of the same value twice gives the same description.
///
/// # Panics
/// On the first broken rule.
pub fn looks_kit<V, S: PartialEq + std::fmt::Debug>(registry: &LookRegistry<V, S>, sample: &V) {
    let names = registry.names();
    assert!(
        names.contains(&registry.default_name().as_str()),
        "the default look is not in the list"
    );
    for name in names {
        let resolved = registry.resolve(name);
        assert!(resolved.unknown.is_none(), "{name} did not resolve");
        assert_eq!(resolved.look.key(), name, "{name} resolved to another look");
        assert_eq!(
            resolved.look.show(sample),
            resolved.look.show(sample),
            "{name} shows the same value twice differently"
        );
    }
    for word in ["no-such-look-at-all", "", "a,b", "DIGITS"] {
        let resolved = registry.resolve(word);
        let unknown = resolved.unknown.expect("an unknown word says so");
        assert_eq!(unknown.asked, word);
        assert_eq!(&unknown.used, registry.default_name());
        assert_eq!(resolved.look.key(), registry.default_name().as_str());
    }
}
