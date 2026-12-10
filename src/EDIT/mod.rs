use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        hash40
    },
    smash_script::*,
    smashline::{*, Priority::*}
};

static mut DARK_ARROW_STACKS: [i32; 8] = [0; 8];
static mut ORBIT_ARROW_TIMER: [i32; 8] = [0; 8];
static mut ORBIT_ANGLE: [f32; 8] = [0.0; 8];
static mut SMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut NEUTRAL_B_CHARGE: [i32; 8] = [0; 8];
static mut DOWN_B_CHARGE: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];

// Variablen für die echte wandernde Neutral-B-Welle & Luft-Sterne
static mut WAVE_TIMER: [i32; 8] = [0; 8];
static mut WAVE_IS_AIR: [bool; 8] = [false; 8];
static mut WAVE_POWER: [f32; 8] = [0.0; 8];
static mut WAVE_LR: [f32; 8] = [1.0; 8];
static mut WAVE_STEP: [f32; 8] = [0.0; 8];

// ==================== SIDE B (Dark Arrows) ====================
unsafe extern "C" fn game_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        let stacks = if entry_id < 8 { DARK_ARROW_STACKS[entry_id] } else { 0 };
        let damage = 10.0 + (stacks as f32 * 4.5);
        let reach = 20.0 + (stacks as f32 * 9.0);
        if entry_id < 8 {
            DARK_ARROW_STACKS[entry_id] = 0;
        }
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), damage, 40, 92, 0, 40, 5.5 + (stacks as f32), 0.0, 6.0, 6.0, Some(0.0), Some(6.0), Some(reach), 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn effect_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 18, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 26, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
    }
}

// ==================== HAUPT-STEUERUNG (Schwebe-Fix + Wandernde Welle + Specials) ====================
unsafe extern "C" fn purin_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }

        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let frame = MotionModule::frame(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_b = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);

        // --- 0. SCHWEBE-POSE-FIX FÜR DAS 3D-MODELL (Verhindert Bone-Stretching!) ---
        // Hält das Modell bei Angriffen, Schild oder Rollen in der sauberen Schwebe-Animation
        if status_kind == *FIGHTER_STATUS_KIND_GUARD
            || status_kind == *FIGHTER_STATUS_KIND_GUARD_ON
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HOLD
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW
        {
            let target_motion = if is_air { Hash40::new("fall") } else { Hash40::new("wait_1") };
            if MotionModule::motion_kind(fighter.module_accessor) != target_motion.hash {
                MotionModule::change_motion(fighter.module_accessor, target_motion, 0.0, 1.0, false, 0.0, false, false);
            }
        }

        if SPECIAL_COOLDOWN[entry_id] > 0 {
            SPECIAL_COOLDOWN[entry_id] -= 1;
            if SPECIAL_COOLDOWN[entry_id] == 15 {
                AttackModule::clear(fighter.module_accessor, 0, false);
            }
        }

        // --- 1. UP SMASH & DOWN SMASH ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
            if frame >= 10.0 && !SMASH_TRIGGERED[entry_id] {
                SMASH_TRIGGERED[entry_id] = true;
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 14.0, 88, 95, 0, 45, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
            }
            if frame >= 16.0 {
                AttackModule::clear(fighter.module_accessor, 2, false);
            }
        } else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4 {
            if frame >= 11.0 && !SMASH_TRIGGERED[entry_id] {
                SMASH_TRIGGERED[entry_id] = true;
                if DARK_ARROW_STACKS[entry_id] < 3 {
                    DARK_ARROW_STACKS[entry_id] += 1;
                }
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 13.0, 35, 90, 0, 40, 7.5, 0.0, 6.0, 11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 13.0, 145, 90, 0, 40, 7.5, 0.0, 6.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
            }
            if frame >= 16.0 {
                AttackModule::clear(fighter.module_accessor, 2, false);
                AttackModule::clear(fighter.module_accessor, 3, false);
            }
        } else {
            SMASH_TRIGGERED[entry_id] = false;
        }

        // --- 2. NEUTRAL B (Aufladen + echte wandernde Schockwelle nach vorne / Sterne in der Luft!) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HOLD
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR
        {
            KineticModule::clear_speed_all(fighter.module_accessor);
            if is_air {
                KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: -0.22, z: 0.0 });
            }

            if is_holding_b && NEUTRAL_B_CHARGE[entry_id] < 60 {
                NEUTRAL_B_CHARGE[entry_id] += 1;
                if NEUTRAL_B_CHARGE[entry_id] % 6 == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.9 + (NEUTRAL_B_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
                }
            } else if SPECIAL_COOLDOWN[entry_id] == 0 {
                let charge_bonus = NEUTRAL_B_CHARGE[entry_id] as f32 / 60.0; // 0.0 bis 1.0
                NEUTRAL_B_CHARGE[entry_id] = 0;
                SPECIAL_COOLDOWN[entry_id] = 22;

                // Startet die wandernde Welle für die nächsten 18 Frames!
                WAVE_TIMER[entry_id] = 18;
                WAVE_IS_AIR[entry_id] = is_air;
                WAVE_POWER[entry_id] = charge_bonus;
                WAVE_LR[entry_id] = PostureModule::lr(fighter.module_accessor);
                WAVE_STEP[entry_id] = 6.0;

                if is_air {
                    StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
                } else {
                    StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
                }
            }
        } else {
            NEUTRAL_B_CHARGE[entry_id] = 0;
        }

        // --- AKTIVE NEUTRAL-B-WELLE BEWEGEN (Boden: Welle nach vorne / Luft: Sterne links & rechts) ---
        if WAVE_TIMER[entry_id] > 0 {
            WAVE_TIMER[entry_id] -= 1;
            let p = WAVE_POWER[entry_id];
            WAVE_STEP[entry_id] += 2.2 + (p * 1.4); // Je stärker aufgeladen, desto schneller & weiter!
            let dist = WAVE_STEP[entry_id];
            let dmg = 12.0 + (p * 14.0);
            let size = 5.5 + (p * 4.5);

            if WAVE_IS_AIR[entry_id] {
// In der Luft: Dunkle Sterne schießen gleichzeitig nach links & rechts!
if WAVE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, dist, 0.0, 0.0, 0.0, 1.1 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, -dist, 0.0, 0.0, 0.0, 1.1 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), dmg, 361, 88, 0, 35, size, 0.0, 6.0, dist, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), dmg, 361, 88, 0, 35, size, 0.0, 6.0, -dist, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else {
// Am Boden: Schwere dunkle Schockwelle wandert nach vorne!
if WAVE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.5, dist, 0.0, 0.0, 0.0, 1.5 + (p * 1.2), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0.0, 3.0, dist, 0.0, 0.0, 0.0, 1.2 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), dmg, 45, 96, 0, 45, size + 1.5, 0.0, 6.5, dist, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if WAVE_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 5, false);
AttackModule::clear(fighter.module_accessor, 6, false);
}
}
// --- 3. UP B (Dark Teleport) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 25;
let stick_x = ControlModule::get_stick_x(fighter.module_accessor);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
let pos = PostureModule::pos(fighter.module_accessor);
PostureModule::set_pos(fighter.module_accessor, &Vector3f { x: (*pos).x + (stick_x * 22.0), y: (*pos).y + 56.0, z: (*pos).z });
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 11.0, 75, 85, 0, 45, 9.5, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL_SPECIAL, true);
}
// --- 4. DOWN B (Aufladen + Rotierender Pfeil) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
KineticModule::clear_speed_all(fighter.module_accessor);
if is_holding_b && DOWN_B_CHARGE[entry_id] < 60 {
DOWN_B_CHARGE[entry_id] += 1;
if DOWN_B_CHARGE[entry_id] % 10 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
ORBIT_ARROW_TIMER[entry_id] = 180 + (DOWN_B_CHARGE[entry_id] * 4);
DOWN_B_CHARGE[entry_id] = 0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
if is_air {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
} else {
DOWN_B_CHARGE[entry_id] = 0;
}
// --- ROTIERENDER DOWN-B-PFEIL ---
if ORBIT_ARROW_TIMER[entry_id] > 0 {
ORBIT_ARROW_TIMER[entry_id] -= 1;
ORBIT_ANGLE[entry_id] += 0.15;
let radius = 13.0;
let offset_z = ORBIT_ANGLE[entry_id].cos() * radius;
let offset_y = 6.0 + ORBIT_ANGLE[entry_id].sin() * 3.0;
if ORBIT_ARROW_TIMER[entry_id] % 3 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, offset_y, offset_z, 0.0, 0.0, 0.0, 0.85, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
if ORBIT_ARROW_TIMER[entry_id] % 8 == 0 {
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 3.0, 361, 30, 0, 20, 4.5, 0.0, offset_y, offset_z, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
} else if ORBIT_ARROW_TIMER[entry_id] % 8 == 3 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
}
}
}
pub fn install() {
Agent::new("purin")
.game_acmd("game_specials", game_specials, Default)
.effect_acmd("effect_specials", effect_specials, Default)
.game_acmd("game_specialairs", game_specials, Default)
.effect_acmd("effect_specialairs", effect_specials, Default)
.on_line(Main, purin_frame)
.install();
}
