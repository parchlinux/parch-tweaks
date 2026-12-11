#[derive(Debug, Clone)]
pub struct EmojiSet {
    pub name: &'static str,
    pub package: &'static str,
    pub description: &'static str,
}

pub const EMOJI_SETS: &[EmojiSet] = &[
    EmojiSet {
        name: "iOS",
        package: "parch-emoji-ios",
        description: "Apple-style emoji for Parch Linux",
    },
    EmojiSet {
        name: "iOS (Arad)",
        package: "parch-emoji-ios-arad",
        description: "iOS emoji with Arad font variant",
    },
    EmojiSet {
        name: "iOS (Estedad)",
        package: "parch-emoji-ios-estedad",
        description: "iOS emoji with Estedad font variant",
    },
    EmojiSet {
        name: "iOS (Mikhak)",
        package: "parch-emoji-ios-mikhak",
        description: "iOS emoji with Mikhak font variant",
    },
];

pub fn get_installed_emoji() -> Option<String> {
    EMOJI_SETS
        .iter()
        .find(|set| crate::packages::is_installed(set.package))
        .map(|set| set.package.to_string())
}

pub fn installed_name() -> Option<&'static str> {
    EMOJI_SETS
        .iter()
        .find(|set| crate::packages::is_installed(set.package))
        .map(|set| set.name)
}
