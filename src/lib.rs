//! # ViaHorizonPlus
//!
//! A multi-version protocol compatibility and legacy emulation native mod for Horizon
//! (Minecraft: Java Edition 26.3 rewrite in Rust).
//!
//! Based on the concepts and architecture of ViaFabricPlus, ported to Rust and
//! integrated using Horizon's `horizon-mixins` system.

pub mod emulation;
pub mod gui;
pub mod hooks;
pub mod mod_runtime;
pub mod protocol;
pub mod state;

pub use emulation::EmulationProfile;
pub use protocol::{HandshakePacket, ProtocolVersion};
pub use state::{ViaHorizonConfig, ViaHorizonState, global_state};

use mod_api::{
    ClientHost, ClientPacketEvent, ClientTickPreEvent, Flow, Hooks, Registrar,
    RegistrationContext, ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, SettingChangedEvent, SettingSpec,
};

#[derive(Default)]
struct ViaHorizonPlusMod;

#[mod_api::horizon_mod]
impl Hooks for ViaHorizonPlusMod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = registrar.register_setting(SettingSpec::choice(
            "protocol",
            "Version du protocole",
            mod_runtime::PROTOCOLS.iter().map(|(name, _)| *name),
            0,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "sword_blocking",
            "Blocage à l'épée 1.8",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "sneak_height",
            "Hauteur sneak 1.8 (1.54m)",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "block_hit",
            "Animation block-hit 1.7/1.8",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "disable_cooldown",
            "Désactiver cooldown 1.9+",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "log_server_packets",
            "Logger les paquets serveur (lecture seule)",
            false,
        ));
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        mod_runtime::reload_from_host(host);
    }

    fn client_tick_pre(&self, _: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        hooks::tick::on_tick();
    }

    fn client_packet(&self, host: &mut dyn ClientHost, event: &mut ClientPacketEvent<'_>) {
        if host.setting_bool("log_server_packets").unwrap_or(false) {
            if let Some(payload) = &event.packet.custom_payload {
                log::info!(
                    "[ViaHorizonPlus][S->C] {}:{} (channel={}, {} bytes)",
                    event.packet.id.namespace(),
                    event.packet.id.path(),
                    payload.channel,
                    payload.data.len()
                );
            } else {
                log::info!(
                    "[ViaHorizonPlus][S->C] {}:{}",
                    event.packet.id.namespace(),
                    event.packet.id.path()
                );
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id == "multiplayer" {
            mod_runtime::ensure_loaded(host);
            mod_runtime::draw_multiplayer_ui(event.draw, &event.screen);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "multiplayer" && event.button == 0 {
            let (w, h) = (event.screen.rect[2], event.screen.rect[3]);
            if mod_runtime::on_multiplayer_click(host, event.screen.mouse, w, h) {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if event.screen.id == "multiplayer" && mod_runtime::on_multiplayer_scroll(event.scroll[1])
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

/// Initializes the ViaHorizonPlus mod runtime.
pub fn init() {
    log::info!("[ViaHorizonPlus] Initialized native mod for Horizon");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_versions() {
        assert_eq!(ProtocolVersion::Release1_8.protocol_number(), 47);
        assert_eq!(ProtocolVersion::HorizonNative.protocol_number(), 777);
        assert_eq!(ProtocolVersion::from_protocol_number(47), Some(ProtocolVersion::Release1_8));
    }

    #[test]
    fn test_handshake_rewrite() {
        let mut packet = HandshakePacket {
            protocol_version: 777,
            server_address: "hypixel.net".to_string(),
            server_port: 25565,
            next_state: protocol::handshake::HandshakeIntent::Login,
        };

        let encoded = packet.encode().expect("encode should succeed");
        let decoded = HandshakePacket::decode(&encoded).expect("decode should succeed");
        assert_eq!(packet, decoded);

        hooks::network::intercept_handshake(&mut packet);
        // Default target is HorizonNative, so protocol_version remains 777
        assert_eq!(packet.protocol_version, 777);

        // Change target to 1.8
        global_state().set_target_protocol(ProtocolVersion::Release1_8);
        hooks::network::intercept_handshake(&mut packet);
        assert_eq!(packet.protocol_version, 47);
    }
}
