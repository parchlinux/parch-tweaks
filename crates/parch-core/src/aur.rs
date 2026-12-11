#[derive(Debug, Clone)]
pub struct AurHelper {
    pub name: &'static str,
    pub package: &'static str,
    pub is_default: bool,
}

pub const AUR_HELPERS: &[AurHelper] = &[
    AurHelper {
        name: "paru",
        package: "paru",
        is_default: true,
    },
    AurHelper {
        name: "yay",
        package: "yay",
        is_default: false,
    },
];

pub fn installed_helpers() -> Vec<&'static str> {
    AUR_HELPERS
        .iter()
        .filter(|helper| crate::packages::binary_exists(helper.name))
        .map(|helper| helper.name)
        .collect()
}

pub fn get_installed_aur_helper() -> Option<String> {
    installed_helpers().first().map(|name| name.to_string())
}
