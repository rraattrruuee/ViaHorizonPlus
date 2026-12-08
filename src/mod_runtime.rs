use std::cell::RefCell;

use mod_api::{ClientHost, DrawContext, ScreenView};

pub const ID: &str = "viahorizonplus";

/// Complete registry of Minecraft versions available in ViaHorizonPlus.
pub const PROTOCOLS: [(&str, i32); 37] = [
    ("Auto-détection (Ping)", 0),
    ("Horizon 26.3 (Natif)", 777),
    ("26.2", 776),
    ("26.1 / 26.1.2", 775),
    ("1.21.11", 774),
    ("1.21.9 / 1.21.10", 773),
    ("1.21.7 / 1.21.8", 772),
    ("1.21.6", 771),
    ("1.21.5", 770),
    ("1.21.4", 769),
    ("1.21.2 / 1.21.3", 768),
    ("1.21 / 1.21.1", 767),
    ("1.20.5 / 1.20.6", 766),
    ("1.20.3 / 1.20.4", 765),
    ("1.20.2", 764),
    ("1.20 / 1.20.1", 763),
    ("1.19.4", 762),
    ("1.19.3", 761),
    ("1.19 / 1.19.2", 760),
    ("1.18.2", 758),
    ("1.17.1", 756),
    ("1.16.4 / 1.16.5", 754),
    ("1.15.2", 578),
    ("1.14.4", 498),
    ("1.13.2", 404),
    ("1.12.2", 340),
    ("1.11.2", 316),
    ("1.10.2", 210),
    ("1.9.4", 110),
    ("1.8.x", 47),
    ("1.7.10", 5),
    ("1.6.4", 78),
    ("1.5.2", 61),
    ("1.4.7", 51),
    ("1.2.5", 29),
    ("1.0.0", 22),
    ("Beta 1.7.3", 14),
];

pub const VISIBLE_ITEMS: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub protocol_index: usize,
    pub sword_blocking: bool,
    pub sneak_height: bool,
    pub block_hit: bool,
    pub disable_cooldown: bool,
    pub hud_indicator: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            protocol_index: 0,
            sword_blocking: true,
            sneak_height: true,
            block_hit: true,
            disable_cooldown: true,
            hud_indicator: true,
        }
    }
}

impl Settings {
    pub fn read(host: &dyn ClientHost) -> Self {
        let protocol_index = host
            .setting(ID, "protocol")
            .and_then(|v| v.trim().parse::<usize>().ok())
            .map_or(0, |idx| idx.min(PROTOCOLS.len() - 1));

        let flag = |key: &str| host.setting(ID, key).is_none_or(|v| v.trim() != "false");

        Self {
            protocol_index,
            sword_blocking: flag("sword_blocking"),
            sneak_height: flag("sneak_height"),
            block_hit: flag("block_hit"),
            disable_cooldown: flag("disable_cooldown"),
            hud_indicator: flag("hud_indicator"),
        }
    }

    pub fn stored(&self) -> Vec<(&'static str, String)> {
        vec![
            ("protocol", self.protocol_index.to_string()),
            ("sword_blocking", self.sword_blocking.to_string()),
            ("sneak_height", self.sneak_height.to_string()),
            ("block_hit", self.block_hit.to_string()),
            ("disable_cooldown", self.disable_cooldown.to_string()),
            ("hud_indicator", self.hud_indicator.to_string()),
        ]
    }
}

#[derive(Clone, Copy, Debug)]
struct UiState {
    dropdown_open: bool,
    settings_open: bool,
    scroll_offset: usize,
}

thread_local! {
    static CURRENT_SETTINGS: RefCell<Option<Settings>> = const { RefCell::new(None) };
    static UI_STATE: RefCell<UiState> = const {
        RefCell::new(UiState {
            dropdown_open: false,
            settings_open: false,
            scroll_offset: 0,
        })
    };
}

pub fn ensure_loaded(host: &dyn ClientHost) {
    CURRENT_SETTINGS.with(|s| {
        let mut borrow = s.borrow_mut();
        if borrow.is_none() {
            *borrow = Some(Settings::read(host));
        }
    });
}

pub fn reload_from_host(host: &dyn ClientHost) {
    let loaded = Settings::read(host);
    set_settings(loaded);
}

pub fn set_settings(settings: Settings) {
    CURRENT_SETTINGS.with(|s| {
        *s.borrow_mut() = Some(settings);
    });
}

pub fn get_settings() -> Settings {
    CURRENT_SETTINGS.with(|s| s.borrow().unwrap_or_default())
}

fn point_in_rect(p: [f32; 2], r: [f32; 4]) -> bool {
    let [px, py] = p;
    let [rx, ry, rw, rh] = r;
    px >= rx && px <= rx + rw && py >= ry && py <= ry + rh
}

pub fn draw_hud_overlay(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    ensure_loaded(host);
    let settings = get_settings();
    if !settings.hud_indicator {
        return;
    }
    let (name, proto) = PROTOCOLS[settings.protocol_index];
    let (label, color) = if settings.protocol_index == 0 {
        ("ViaHorizonPlus: Auto (Ping)".to_string(), 0xFFFFAA00)
    } else {
        (format!("ViaHorizonPlus: {} (v{})", name, proto), 0xFF55FFFF)
    };
    let text_w = draw.text_width(&label);
    let rect = [6.0, 6.0, text_w + 12.0, 16.0];
    draw.fill(rect, 0xAA14141C);
    draw.fill([rect[0], rect[1], rect[2], 1.0], 0xFF6A36C2);
    draw.fill([rect[0], rect[1] + rect[3] - 1.0, rect[2], 1.0], 0xFF6A36C2);
    draw.text(&label, [rect[0] + 6.0, rect[1] + 4.0], color, true);
}

pub fn draw_multiplayer_ui(draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    let settings = get_settings();
    let ui = UI_STATE.with(|u| *u.borrow());

    let (w, h) = (screen.rect[2], screen.rect[3]);
    let mouse = screen.mouse;

    // Header buttons (top right)
    let btn_ver_rect = [w - 195.0, 6.0, 190.0, 20.0];
    let btn_set_rect = [w - 275.0, 6.0, 75.0, 20.0];

    let ver_hover = point_in_rect(mouse, btn_ver_rect);
    let set_hover = point_in_rect(mouse, btn_set_rect);

    // 1. Draw "⚙ Via" button
    let set_bg = if set_hover || ui.settings_open {
        0xFF432A78
    } else {
        0xFF2A2A2A
    };
    draw.fill(btn_set_rect, set_bg);
    draw.fill(
        [btn_set_rect[0], btn_set_rect[1], btn_set_rect[2], 1.0],
        0xFF6A36C2,
    );
    draw.fill(
        [
            btn_set_rect[0],
            btn_set_rect[1] + btn_set_rect[3] - 1.0,
            btn_set_rect[2],
            1.0,
        ],
        0xFF111111,
    );
    draw.text(
        "⚙ Via",
        [btn_set_rect[0] + 18.0, btn_set_rect[1] + 6.0],
        0xFFFFFFFF,
        true,
    );

    // 2. Draw Version Selector button
    let (cur_name, cur_proto) = PROTOCOLS[settings.protocol_index];
    let (ver_label, text_color) = if settings.protocol_index == 0 {
        ("⚡ Auto (Ping) ▼".to_string(), 0xFFFFAA00)
    } else {
        (format!("🌐 {} (v{}) ▼", cur_name, cur_proto), 0xFF55FFFF)
    };

    let ver_bg = if ver_hover || ui.dropdown_open {
        0xFF432A78
    } else {
        0xFF2A2A2A
    };
    draw.fill(btn_ver_rect, ver_bg);
    draw.fill(
        [btn_ver_rect[0], btn_ver_rect[1], btn_ver_rect[2], 1.0],
        0xFF6A36C2,
    );
    draw.fill(
        [
            btn_ver_rect[0],
            btn_ver_rect[1] + btn_ver_rect[3] - 1.0,
            btn_ver_rect[2],
            1.0,
        ],
        0xFF111111,
    );
    draw.text(
        &ver_label,
        [btn_ver_rect[0] + 8.0, btn_ver_rect[1] + 6.0],
        text_color,
        true,
    );

    // 3. Draw Version Dropdown list if opened
    if ui.dropdown_open {
        let item_h = 17.0;
        let menu_w = 210.0;
        let visible_count = VISIBLE_ITEMS.min(PROTOCOLS.len());
        let menu_h = (visible_count as f32) * item_h + 26.0;
        let menu_rect = [w - 215.0, 28.0, menu_w, menu_h];

        // Background shadow & panel
        draw.fill(
            [
                menu_rect[0] - 2.0,
                menu_rect[1] - 2.0,
                menu_w + 4.0,
                menu_h + 4.0,
            ],
            0x88000000,
        );
        draw.fill(menu_rect, 0xFA14141C);
        draw.fill(
            [menu_rect[0], menu_rect[1], menu_rect[2], 1.5],
            0xFF6A36C2,
        );
        draw.fill(
            [
                menu_rect[0],
                menu_rect[1] + menu_rect[3] - 1.5,
                menu_rect[2],
                1.5,
            ],
            0xFF6A36C2,
        );
        draw.fill(
            [menu_rect[0], menu_rect[1], 1.5, menu_rect[3]],
            0xFF6A36C2,
        );
        draw.fill(
            [
                menu_rect[0] + menu_rect[2] - 1.5,
                menu_rect[1],
                1.5,
                menu_rect[3],
            ],
            0xFF6A36C2,
        );

        // Header hint
        let header_text = format!(
            "SÉLECTION DU PROTOCOLE ({}/{})",
            ui.scroll_offset + 1,
            PROTOCOLS.len()
        );
        draw.text(
            &header_text,
            [menu_rect[0] + 6.0, menu_rect[1] + 4.0],
            0xFFFFAA00,
            true,
        );

        // Scroll buttons
        let btn_prev_rect = [menu_rect[0] + menu_w - 42.0, menu_rect[1] + 2.0, 18.0, 14.0];
        let btn_next_rect = [menu_rect[0] + menu_w - 20.0, menu_rect[1] + 2.0, 18.0, 14.0];
        draw.fill(
            btn_prev_rect,
            if point_in_rect(mouse, btn_prev_rect) {
                0xFF5B39A8
            } else {
                0xFF33333E
            },
        );
        draw.text(
            "▲",
            [btn_prev_rect[0] + 4.0, btn_prev_rect[1] + 2.0],
            0xFFFFFFFF,
            false,
        );
        draw.fill(
            btn_next_rect,
            if point_in_rect(mouse, btn_next_rect) {
                0xFF5B39A8
            } else {
                0xFF33333E
            },
        );
        draw.text(
            "▼",
            [btn_next_rect[0] + 4.0, btn_next_rect[1] + 2.0],
            0xFFFFFFFF,
            false,
        );

        // Render visible items
        for i in 0..visible_count {
            let actual_idx = ui.scroll_offset + i;
            if actual_idx >= PROTOCOLS.len() {
                break;
            }
            let (name, proto) = PROTOCOLS[actual_idx];
            let item_y = menu_rect[1] + 19.0 + (i as f32) * item_h;
            let item_rect = [menu_rect[0] + 3.0, item_y, menu_rect[2] - 6.0, item_h];
            let item_hover = point_in_rect(mouse, item_rect);

            let is_selected = actual_idx == settings.protocol_index;
            if is_selected {
                draw.fill(item_rect, 0xFF3D256B);
            } else if item_hover {
                draw.fill(item_rect, 0xFF5B39A8);
            }

            let bullet = if is_selected { "● " } else { "  " };
            let display_name = if actual_idx == 0 {
                format!("{}⚡ {}", bullet, name)
            } else {
                format!("{}{}", bullet, name)
            };

            let name_color = if is_selected {
                0xFF55FF55
            } else if actual_idx == 0 {
                0xFFFFAA00
            } else if item_hover {
                0xFFFFFFFF
            } else {
                0xFFDDDDDD
            };
            draw.text(
                &display_name,
                [item_rect[0] + 4.0, item_y + 3.0],
                name_color,
                true,
            );

            if actual_idx > 0 {
                let proto_text = format!("v{}", proto);
                let proto_w = draw.text_width(&proto_text);
                let proto_x = item_rect[0] + item_rect[2] - proto_w - 6.0;
                draw.text(&proto_text, [proto_x, item_y + 3.0], 0xFFAAAAAA, true);
            }
        }
    }

    // 4. Draw Via Settings Modal if opened
    if ui.settings_open {
        // Backdrop
        draw.fill([0.0, 0.0, w, h], 0x88000000);

        let modal_w = 320.0;
        let modal_h = 225.0;
        let modal_x = ((w - modal_w) / 2.0).floor();
        let modal_y = ((h - modal_h) / 2.0).floor();
        let modal_rect = [modal_x, modal_y, modal_w, modal_h];

        // Box & border
        draw.fill(modal_rect, 0xFB1A1A22);
        draw.fill([modal_x, modal_y, modal_w, 2.0], 0xFF6A36C2);
        draw.fill([modal_x, modal_y + modal_h - 2.0, modal_w, 2.0], 0xFF6A36C2);
        draw.fill([modal_x, modal_y, 2.0, modal_h], 0xFF6A36C2);
        draw.fill([modal_x + modal_w - 2.0, modal_y, 2.0, modal_h], 0xFF6A36C2);

        // Header
        draw.text(
            "ViaHorizonPlus — Réglages d'émulation",
            [modal_x + 16.0, modal_y + 12.0],
            0xFFFFAA00,
            true,
        );

        let on = |b: bool| if b { "OUI" } else { "NON" };

        let opt1_rect = [modal_x + 16.0, modal_y + 38.0, modal_w - 32.0, 20.0];
        draw.fill(
            opt1_rect,
            if point_in_rect(mouse, opt1_rect) {
                0xFF5B39A8
            } else {
                0xFF2A2A32
            },
        );
        draw.text(
            &format!("Blocage épée 1.8: {}", on(settings.sword_blocking)),
            [opt1_rect[0] + 10.0, opt1_rect[1] + 6.0],
            0xFFFFFFFF,
            true,
        );

        let opt2_rect = [modal_x + 16.0, modal_y + 64.0, modal_w - 32.0, 20.0];
        draw.fill(
            opt2_rect,
            if point_in_rect(mouse, opt2_rect) {
                0xFF5B39A8
            } else {
                0xFF2A2A32
            },
        );
        draw.text(
            &format!("Hauteur sneak 1.8 (1.54m): {}", on(settings.sneak_height)),
            [opt2_rect[0] + 10.0, opt2_rect[1] + 6.0],
            0xFFFFFFFF,
            true,
        );

        let opt3_rect = [modal_x + 16.0, modal_y + 90.0, modal_w - 32.0, 20.0];
        draw.fill(
            opt3_rect,
            if point_in_rect(mouse, opt3_rect) {
                0xFF5B39A8
            } else {
                0xFF2A2A32
            },
        );
        draw.text(
            &format!("Animation block-hit: {}", on(settings.block_hit)),
            [opt3_rect[0] + 10.0, opt3_rect[1] + 6.0],
            0xFFFFFFFF,
            true,
        );

        let opt4_rect = [modal_x + 16.0, modal_y + 116.0, modal_w - 32.0, 20.0];
        draw.fill(
            opt4_rect,
            if point_in_rect(mouse, opt4_rect) {
                0xFF5B39A8
            } else {
                0xFF2A2A32
            },
        );
        draw.text(
            &format!("Désactiver cooldown 1.9+: {}", on(settings.disable_cooldown)),
            [opt4_rect[0] + 10.0, opt4_rect[1] + 6.0],
            0xFFFFFFFF,
            true,
        );

        draw.text(
            "ViaHorizonPlus — GPL-3.0-or-later",
            [modal_x + 18.0, modal_y + 144.0],
            0xFF888888,
            false,
        );

        let close_rect = [
            modal_x + (modal_w - 100.0) / 2.0,
            modal_y + modal_h - 32.0,
            100.0,
            20.0,
        ];
        draw.fill(
            close_rect,
            if point_in_rect(mouse, close_rect) {
                0xFF6A36C2
            } else {
                0xFF432A78
            },
        );
        draw.text(
            "Fermer",
            [close_rect[0] + 28.0, close_rect[1] + 6.0],
            0xFFFFFFFF,
            true,
        );
    }
}

pub fn on_multiplayer_click(host: &dyn ClientHost, mouse: [f32; 2], w: f32, h: f32) -> bool {
    let mut ui = UI_STATE.with(|u| *u.borrow());
    let mut settings = get_settings();

    // 1. Settings modal interactions
    if ui.settings_open {
        let modal_w = 320.0;
        let modal_h = 225.0;
        let modal_x = ((w - modal_w) / 2.0).floor();
        let modal_y = ((h - modal_h) / 2.0).floor();
        let modal_rect = [modal_x, modal_y, modal_w, modal_h];

        if !point_in_rect(mouse, modal_rect) {
            ui.settings_open = false;
            UI_STATE.with(|u| *u.borrow_mut() = ui);
            return true;
        }

        let opt1_rect = [modal_x + 16.0, modal_y + 38.0, modal_w - 32.0, 20.0];
        let opt2_rect = [modal_x + 16.0, modal_y + 64.0, modal_w - 32.0, 20.0];
        let opt3_rect = [modal_x + 16.0, modal_y + 90.0, modal_w - 32.0, 20.0];
        let opt4_rect = [modal_x + 16.0, modal_y + 116.0, modal_w - 32.0, 20.0];
        let close_rect = [
            modal_x + (modal_w - 100.0) / 2.0,
            modal_y + modal_h - 32.0,
            100.0,
            20.0,
        ];

        let mut changed = false;
        if point_in_rect(mouse, opt1_rect) {
            settings.sword_blocking = !settings.sword_blocking;
            changed = true;
        } else if point_in_rect(mouse, opt2_rect) {
            settings.sneak_height = !settings.sneak_height;
            changed = true;
        } else if point_in_rect(mouse, opt3_rect) {
            settings.block_hit = !settings.block_hit;
            changed = true;
        } else if point_in_rect(mouse, opt4_rect) {
            settings.disable_cooldown = !settings.disable_cooldown;
            changed = true;
        } else if point_in_rect(mouse, close_rect) {
            ui.settings_open = false;
            UI_STATE.with(|u| *u.borrow_mut() = ui);
            return true;
        }

        if changed {
            set_settings(settings);
            for (key, value) in settings.stored() {
                host.set_setting(ID, key, &value);
            }
        }
        return true;
    }

    // 2. Dropdown interactions
    if ui.dropdown_open {
        let menu_w = 210.0;
        let item_h = 17.0;
        let visible_count = VISIBLE_ITEMS.min(PROTOCOLS.len());
        let menu_h = (visible_count as f32) * item_h + 26.0;
        let menu_rect = [w - 215.0, 28.0, menu_w, menu_h];

        if point_in_rect(mouse, menu_rect) {
            let btn_prev_rect = [menu_rect[0] + menu_w - 42.0, menu_rect[1] + 2.0, 18.0, 14.0];
            let btn_next_rect = [menu_rect[0] + menu_w - 20.0, menu_rect[1] + 2.0, 18.0, 14.0];

            if point_in_rect(mouse, btn_prev_rect) {
                if ui.scroll_offset > 0 {
                    ui.scroll_offset -= 1;
                    UI_STATE.with(|u| *u.borrow_mut() = ui);
                }
                return true;
            }
            if point_in_rect(mouse, btn_next_rect) {
                if ui.scroll_offset + visible_count < PROTOCOLS.len() {
                    ui.scroll_offset += 1;
                    UI_STATE.with(|u| *u.borrow_mut() = ui);
                }
                return true;
            }

            let items_y_start = menu_rect[1] + 19.0;
            if mouse[1] >= items_y_start {
                let row = ((mouse[1] - items_y_start) / item_h) as usize;
                let actual_idx = ui.scroll_offset + row;
                if actual_idx < PROTOCOLS.len() {
                    settings.protocol_index = actual_idx;
                    set_settings(settings);
                    for (key, value) in settings.stored() {
                        host.set_setting(ID, key, &value);
                    }
                    ui.dropdown_open = false;
                    UI_STATE.with(|u| *u.borrow_mut() = ui);
                    log::info!(
                        "[ViaHorizonPlus] Changed protocol to: {} (proto {})",
                        PROTOCOLS[actual_idx].0,
                        PROTOCOLS[actual_idx].1
                    );
                    return true;
                }
            }
            return true;
        }

        ui.dropdown_open = false;
        UI_STATE.with(|u| *u.borrow_mut() = ui);
    }

    // 3. Header buttons
    let btn_ver_rect = [w - 195.0, 6.0, 190.0, 20.0];
    let btn_set_rect = [w - 275.0, 6.0, 75.0, 20.0];

    if point_in_rect(mouse, btn_ver_rect) {
        ui.dropdown_open = !ui.dropdown_open;
        ui.settings_open = false;
        UI_STATE.with(|u| *u.borrow_mut() = ui);
        return true;
    }

    if point_in_rect(mouse, btn_set_rect) {
        ui.settings_open = !ui.settings_open;
        ui.dropdown_open = false;
        UI_STATE.with(|u| *u.borrow_mut() = ui);
        return true;
    }

    false
}

pub fn on_multiplayer_scroll(scroll_y: f64) -> bool {
    let mut ui = UI_STATE.with(|u| *u.borrow());
    if ui.dropdown_open {
        let visible_count = VISIBLE_ITEMS.min(PROTOCOLS.len());
        if scroll_y > 0.0 && ui.scroll_offset > 0 {
            ui.scroll_offset -= 1;
            UI_STATE.with(|u| *u.borrow_mut() = ui);
            return true;
        } else if scroll_y < 0.0 && ui.scroll_offset + visible_count < PROTOCOLS.len() {
            ui.scroll_offset += 1;
            UI_STATE.with(|u| *u.borrow_mut() = ui);
            return true;
        }
    }
    false
}
