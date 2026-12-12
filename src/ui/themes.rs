use crate::domain::BinderThemeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinderThemeConfig {
    pub id: BinderThemeId,
    pub name: &'static str,
    pub short_name: &'static str,
    pub swatch: &'static str,
    pub css_class: &'static str,
}

pub fn get_binder_theme(id: BinderThemeId) -> BinderThemeConfig {
    match id {
        BinderThemeId::VaultObsidian => BinderThemeConfig {
            id: BinderThemeId::VaultObsidian,
            name: "Vault Obsidian",
            short_name: "Vault",
            swatch: "#11141c",
            css_class: "theme-vault-obsidian",
        },
        BinderThemeId::CollectorIvory => BinderThemeConfig {
            id: BinderThemeId::CollectorIvory,
            name: "Gallery White",
            short_name: "Gallery",
            swatch: "#e5e7eb",
            css_class: "theme-collector-ivory",
        },
        BinderThemeId::IndigoFolio => BinderThemeConfig {
            id: BinderThemeId::IndigoFolio,
            name: "Midnight Indigo",
            short_name: "Midnight",
            swatch: "#1e1b4b",
            css_class: "theme-indigo-folio",
        },
        BinderThemeId::CrimsonVelvet => BinderThemeConfig {
            id: BinderThemeId::CrimsonVelvet,
            name: "Crimson Archive",
            short_name: "Crimson",
            swatch: "#4c1120",
            css_class: "theme-crimson-velvet",
        },
        BinderThemeId::EmeraldArchive => BinderThemeConfig {
            id: BinderThemeId::EmeraldArchive,
            name: "Emerald Forest",
            short_name: "Emerald",
            swatch: "#064e3b",
            css_class: "theme-emerald-archive",
        },
    }
}

pub fn all_binder_themes() -> [BinderThemeConfig; 5] {
    [
        get_binder_theme(BinderThemeId::VaultObsidian),
        get_binder_theme(BinderThemeId::CollectorIvory),
        get_binder_theme(BinderThemeId::IndigoFolio),
        get_binder_theme(BinderThemeId::CrimsonVelvet),
        get_binder_theme(BinderThemeId::EmeraldArchive),
    ]
}
