// RMK src/config/via_keycode.rs (MIT/Apache-2.0) kopyasi
#![allow(clippy::all)]
use rmk_types::action::{Action, KeyAction, KeyboardAction};
use rmk_types::keycode::{HidKeyCode, KeyCode, SpecialKey};
use rmk_types::modifier::ModifierCombination;
macro_rules! warn { ($($t:tt)*) => { eprintln!($($t)*) } }
pub fn to_via_keycode(key_action: KeyAction) -> u16 {
    match key_action {
        KeyAction::No => 0x0000,
        KeyAction::Transparent => 0x0001,
        KeyAction::Single(a) => match a {
            Action::Key(k) => match k {
                KeyCode::Hid(hid_keycode) => hid_keycode as u16,
                // Consumer and SystemControl keys are automatically converted to HID keycodes
                // which are natively supported in VIA protocol
                KeyCode::Consumer(consumer_key) => {
                    if let Some(hid_keycode) = consumer_key.to_hid_keycode() {
                        hid_keycode as u16
                    } else {
                        warn!(
                            "Consumer key {:?} has no corresponding HID keycode for VIA",
                            consumer_key
                        );
                        0
                    }
                }
                KeyCode::SystemControl(system_key) => {
                    if let Some(hid_keycode) = system_key.to_hid_keycode() {
                        hid_keycode as u16
                    } else {
                        warn!(
                            "SystemControl key {:?} has no corresponding HID keycode for VIA",
                            system_key
                        );
                        0
                    }
                }
                _ => {
                    warn!("KeyCode variant {:?} not supported by via", k);
                    0
                }
            },
            Action::KeyWithModifier(k, m) => ((m.into_packed_bits() as u16) << 8) | k as u16,
            Action::LayerToggleOnly(l) => 0x5200 | l as u16,
            Action::LayerOn(l) => 0x5220 | l as u16,
            Action::DefaultLayer(l) => 0x5240 | l as u16,
            Action::PersistentDefaultLayer(l) => 0x52E0 | l as u16,
            Action::LayerToggle(l) => 0x5260 | l as u16,
            Action::TriLayerLower => 0x7c77,
            Action::TriLayerUpper => 0x7c78,
            Action::Light(rmk_types::action::LightAction::RgbHui) => 0x7823,
            Action::Light(rmk_types::action::LightAction::RgbHud) => 0x7824,
            Action::Light(rmk_types::action::LightAction::RgbSai) => 0x7825,
            Action::Light(rmk_types::action::LightAction::RgbSad) => 0x7826,
            Action::Light(rmk_types::action::LightAction::RgbModePlain) => 0x782B,
            Action::Light(rmk_types::action::LightAction::RgbModeBreathe) => 0x782C,
            Action::Light(rmk_types::action::LightAction::RgbModeRainbow) => 0x782D,
            Action::Light(rmk_types::action::LightAction::RgbModeSwirl) => 0x782E,
            Action::Light(rmk_types::action::LightAction::RgbModeSnake) => 0x782F,
            Action::Light(rmk_types::action::LightAction::RgbTog) => 0x7820,
            Action::Light(rmk_types::action::LightAction::RgbModeForward) => 0x7821,
            Action::Light(rmk_types::action::LightAction::RgbModeReverse) => 0x7822,
            Action::Light(rmk_types::action::LightAction::RgbVai) => 0x7827,
            Action::Light(rmk_types::action::LightAction::RgbVad) => 0x7828,
            Action::Light(rmk_types::action::LightAction::RgbSpi) => 0x7829,
            Action::Light(rmk_types::action::LightAction::RgbSpd) => 0x782A,
            Action::TriggerMacro(idx) => 0x7700 + (idx as u16),
            Action::OneShotLayer(l) => {
                // One-shot layer
                if l < 32 { 0x5280 | l as u16 } else { 0x0000 }
            }
            Action::OneShotModifier(m) => {
                // One-shot modifier
                let modifier_bits = m.into_packed_bits();
                0x52A0 | modifier_bits as u16
            }
            Action::LayerOnWithModifier(l, m) => {
                if l < 16 {
                    0x5000 | ((l as u16) << 5) | ((m.into_packed_bits() & 0b11111) as u16)
                } else {
                    0
                }
            }
            Action::KeyboardControl(c) => match c {
                KeyboardAction::Bootloader => 0x7c00,
                KeyboardAction::Reboot => 0x7c01,
                KeyboardAction::ClearEeprom => 0x7c03,
                KeyboardAction::ComboOn => 0x7c50,
                KeyboardAction::ComboOff => 0x7c51,
                KeyboardAction::ComboToggle => 0x7c52,
                KeyboardAction::CapsWordToggle => 0x7c73,
                _ => {
                    warn!("KeyboardAction: {:?} vial is not supported yet", c);
                    0
                }
            },
            Action::Special(special_key) => match special_key {
                SpecialKey::GraveEscape => 0x7c16,
                SpecialKey::Repeat => 0x7c79,
                _ => {
                    warn!("SpecialKey variant {:?} not supported by via", special_key);
                    0
                }
            },
            Action::User(id) => (id as u16 & 0x1F) | 0x7E00,
            _ => {
                warn!("Action: {:?} in vial is not supported yet", a);
                0
            }
        },
        KeyAction::Tap(_) => {
            warn!("Tap action is not supported by via");
            0
        }
        KeyAction::TapHold(tap, hold, _) => match hold {
            // Layer tap toggle: tap toggles layer `l`, hold activates it momentarily
            Action::LayerOn(l) if tap == Action::LayerToggle(l) && l < 32 => 0x52C0 | l as u16,
            Action::LayerOn(l) => {
                if l > 16 {
                    0
                } else {
                    let keycode = match tap {
                        Action::Key(KeyCode::Hid(k)) => k as u16,
                        _ => 0,
                    };
                    0x4000 | ((l as u16) << 8) | keycode
                }
            }
            Action::Modifier(m) => {
                match tap {
                    Action::KeyWithModifier(k, sm) if sm == ModifierCombination::LSHIFT => match k {
                        // Space cadet keys
                        HidKeyCode::Kc9 if m == ModifierCombination::LCTRL => 0x7C18,
                        HidKeyCode::Kc0 if m == ModifierCombination::RCTRL => 0x7C19,
                        HidKeyCode::Kc9 if m == ModifierCombination::LSHIFT => 0x7C1A,
                        HidKeyCode::Kc0 if m == ModifierCombination::RSHIFT => 0x7C1B,
                        HidKeyCode::Kc9 if m == ModifierCombination::LALT => 0x7C1C,
                        HidKeyCode::Kc0 if m == ModifierCombination::RALT => 0x7C1D,
                        _ => 0,
                    },
                    Action::Key(KeyCode::Hid(k)) => 0x2000 | ((m.into_packed_bits() as u16) << 8) | (k as u16),
                    _ => 0,
                }
            }
            _ => 0x0000,
        },
        KeyAction::Morse(index) => {
            // Tap dance keycodes: 0x5700..=0x57FF
            0x5700 | (index as u16)
        }
        _ => {
            warn!("KeyAction variant {:?} not supported by via", key_action);
            0
        }
    }
}

/// Convert via keycode to KeyAction.
pub fn from_via_keycode(via_keycode: u16) -> KeyAction {
    match via_keycode {
        0x0000 => KeyAction::No,
        0x0001 => KeyAction::Transparent,
        0x0002..=0x00FF => KeyAction::Single(Action::Key(KeyCode::Hid((via_keycode as u8).into()))),
        0x0100..=0x1FFF => {
            // WithModifier. Modifiers only apply to HID keyboard keys, so the key narrows to HidKeyCode.
            let modifier = ModifierCombination::from_packed_bits((via_keycode >> 8) as u8);
            KeyAction::Single(Action::KeyWithModifier((via_keycode as u8).into(), modifier))
        }
        0x2000..=0x3FFF => {
            // Modifier tap-hold.
            let keycode = KeyCode::Hid((via_keycode as u8).into());
            let modifier = ModifierCombination::from_packed_bits(((via_keycode >> 8) & 0b11111) as u8);
            KeyAction::TapHold(Action::Key(keycode), Action::Modifier(modifier), u8::MAX)
        }
        0x4000..=0x4FFF => {
            // Layer tap-hold.
            let layer = (via_keycode >> 8) & 0xF;
            let keycode = KeyCode::Hid((via_keycode as u8).into());
            KeyAction::TapHold(Action::Key(keycode), Action::LayerOn(layer as u8), u8::MAX)
        }
        0x5000..=0x51FF => {
            let layer = (via_keycode >> 5) & 0xF;
            let modifier = ModifierCombination::from_packed_bits((via_keycode & 0b11111) as u8);
            KeyAction::Single(Action::LayerOnWithModifier(layer as u8, modifier))
        }
        0x5200..=0x521F => {
            // Activate layer X and deactivate other layers(except default layer)
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::LayerToggleOnly(layer))
        }
        0x5220..=0x523F => {
            // Layer activate
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::LayerOn(layer))
        }
        0x5240..=0x525F => {
            // Set default layer
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::DefaultLayer(layer))
        }
        0x5260..=0x527F => {
            // Layer toggle
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::LayerToggle(layer))
        }
        0x5280..=0x529F => {
            // One-shot layer
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::OneShotLayer(layer))
        }
        0x52A0..=0x52BF => {
            // One-shot modifier
            let m = ModifierCombination::from_packed_bits((via_keycode & 0x1F) as u8);
            KeyAction::Single(Action::OneShotModifier(m))
        }
        0x52C0..=0x52DF => {
            // Layer tap toggle: tap toggles the layer, hold activates it momentarily
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::TapHold(Action::LayerToggle(layer), Action::LayerOn(layer), u8::MAX)
        }
        0x52E0..=0x52FF => {
            // Persistent default layer (PDF)
            let layer = via_keycode as u8 & 0x1F;
            KeyAction::Single(Action::PersistentDefaultLayer(layer))
        }
        0x5700..=0x57FF => {
            // Tap dance
            let index = (via_keycode & 0xFF) as u8;
            KeyAction::Morse(index)
        }
        0x7000..=0x701F => {
            // TODO: QMK functions, such as swap ctrl/caps, gui on, haptic, music, clicky, combo, RGB, etc
            warn!("QMK functions {:#X} not supported", via_keycode);
            KeyAction::No
        }
        0x7700..=0x77FF => KeyAction::Single(Action::TriggerMacro(via_keycode as u8)),
        0x7820 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbTog)),
        0x7821 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeForward)),
        0x7822 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeReverse)),
        0x7827 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbVai)),
        0x7828 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbVad)),
        0x7829 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbSpi)),
        0x782A => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbSpd)),
        0x7823 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbHui)),
        0x7824 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbHud)),
        0x7825 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbSai)),
        0x7826 => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbSad)),
        0x782B => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModePlain)),
        0x782C => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeBreathe)),
        0x782D => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeRainbow)),
        0x782E => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeSwirl)),
        0x782F => KeyAction::Single(Action::Light(rmk_types::action::LightAction::RgbModeSnake)),
        0x7800..=0x783F => {
            // TODO: backlight and rgb configuration
            warn!("Backlight and RGB configuration key not supported");
            KeyAction::No
        }
        0x7C00 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::Bootloader)),
        0x7C01 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::Reboot)),
        0x7C03 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::ClearEeprom)),
        0x7C50 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::ComboOn)),
        0x7C51 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::ComboOff)),
        0x7C52 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::ComboToggle)),
        0x7C16 => KeyAction::Single(Action::Special(SpecialKey::GraveEscape)),
        0x7C73 => KeyAction::Single(Action::KeyboardControl(KeyboardAction::CapsWordToggle)),
        0x7C77 => KeyAction::Single(Action::TriLayerLower),
        0x7C78 => KeyAction::Single(Action::TriLayerUpper),
        0x7C79 => KeyAction::Single(Action::Special(SpecialKey::Repeat)),
        0x7C18 => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc9, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::LCTRL),
            u8::MAX,
        ),
        0x7C19 => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc0, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::RCTRL),
            u8::MAX,
        ),
        0x7C1A => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc9, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::LSHIFT),
            u8::MAX,
        ),
        0x7C1B => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc0, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::RSHIFT),
            u8::MAX,
        ),
        0x7C1C => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc9, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::LALT),
            u8::MAX,
        ),
        0x7C1D => KeyAction::TapHold(
            Action::KeyWithModifier(HidKeyCode::Kc0, ModifierCombination::LSHIFT),
            Action::Modifier(ModifierCombination::RALT),
            u8::MAX,
        ),
        // RS Enter (SC_SENT): decode only. Re-encodes as the equivalent RShift mod-tap (0x3228).
        0x7C1E => KeyAction::TapHold(
            Action::Key(KeyCode::Hid(HidKeyCode::Enter)),
            Action::Modifier(ModifierCombination::RSHIFT),
            u8::MAX,
        ),
        0x7C02..=0x7C5F => {
            // TODO: Reset/Haptic/Auto shift(AS)/Dynamic macro
            warn!(
                "Reset/Haptic/Auto shift(AS)/Dynamic macro not supported: {:#X}",
                via_keycode
            );
            KeyAction::No
        }
        0x7E00..=0x7E1F => {
            // QK_KB_N, aka UserN
            KeyAction::Single(Action::User(via_keycode as u8 & 0x1F))
        }
        _ => {
            warn!("Via keycode {:#X} is not processed", via_keycode);
            KeyAction::No
        }
    }
}

