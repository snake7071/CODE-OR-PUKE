//! Translations for the few strings drawn by Rust (tray menu, settings window title).
//! The settings window itself is translated in src/i18n.ts.

pub const LANGS: &[&str] = &["en", "ru", "uk", "de", "fr", "es", "pt", "it", "pl", "ja", "zh", "ko"];

pub struct Tray {
    pub settings: &'static str,
    pub toggle: &'static str,
    pub reload: &'static str,
    pub quit: &'static str,
    pub settings_title: &'static str,
}

pub fn tray(lang: &str) -> Tray {
    let (settings, toggle, reload, quit, settings_title) = match lang {
        "ru" => ("Настройки…", "Показать / скрыть", "Перезагрузить спрайты", "Выход", "femmeSoul — настройки"),
        "uk" => ("Налаштування…", "Показати / сховати", "Перезавантажити спрайти", "Вийти", "femmeSoul — налаштування"),
        "de" => ("Einstellungen…", "Anzeigen / ausblenden", "Sprites neu laden", "Beenden", "femmeSoul — Einstellungen"),
        "fr" => ("Paramètres…", "Afficher / masquer", "Recharger les sprites", "Quitter", "femmeSoul — paramètres"),
        "es" => ("Ajustes…", "Mostrar / ocultar", "Recargar sprites", "Salir", "femmeSoul — ajustes"),
        "pt" => ("Configurações…", "Mostrar / ocultar", "Recarregar sprites", "Sair", "femmeSoul — configurações"),
        "it" => ("Impostazioni…", "Mostra / nascondi", "Ricarica gli sprite", "Esci", "femmeSoul — impostazioni"),
        "pl" => ("Ustawienia…", "Pokaż / ukryj", "Przeładuj sprite’y", "Zakończ", "femmeSoul — ustawienia"),
        "ja" => ("設定…", "表示 / 非表示", "スプライトを再読み込み", "終了", "femmeSoul — 設定"),
        "zh" => ("设置…", "显示 / 隐藏", "重新加载精灵图", "退出", "femmeSoul — 设置"),
        "ko" => ("설정…", "보이기 / 숨기기", "스프라이트 다시 불러오기", "종료", "femmeSoul — 설정"),
        _ => ("Settings…", "Show / hide", "Reload sprites", "Quit", "femmeSoul — settings"),
    };
    Tray { settings, toggle, reload, quit, settings_title }
}
