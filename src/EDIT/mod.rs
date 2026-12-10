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
static mut ORBIT_MAX_TIMER: [i32; 8] = [1; 8];
static mut ORBIT_MAX_RADIUS: [f32; 8] = [13.0; 8];
static mut ORBIT_ANGLE: [f32; 8] = [0.0; 8];
static mut SMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut NEUTRAL_B_CHARGE: [i32; 8] = [0; 8];
static mut SIDE_B_CHARGE: [i32; 8] = [0; 8];
static mut DOWN_B_CHARGE: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];

// Variablen für die Neutral-B-Welle
static mut WAVE_TIMER: [i32; 8] = [0; 8];
static mut WAVE_IS_AIR: [bool; 8] = [false; 8];
static mut WAVE_POWER: [f32; 8] = [0.0; 8];
static mut WAVE_STEP: [f32; 8] = [0.0; 8];

// Variablen für das fliegende Side-B Dark-Arrow-Projektil
static mut ARROW_ACTIVE: [bool; 8] = [false; 8];
static mut ARROW_TIMER: [i32; 8] = [0; 8];
static mut ARROW_X: [f32; 8] = [0.0; 8];
static mut ARROW_Y: [f32; 8] = [0.0; 8];
static mut ARROW_VX: [f32; 8] = [0.0; 8];
static mut ARROW_VY: [f32; 8] = [0.0; 8];
static mut ARROW_POWER: [f32; 8] = [0.0; 8];

// Variablen für Forward Smash (Stufe 1: Kleiner Laser / Stufe 2: 3-Sekunden-Dauerstrahl)
static mut FSMASH_CHARGE: [i32; 8] = [0; 8];
static mut LASER_BEAM_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_ACTIVE: [bool; 8] = [false; 8];
static mut MINI_LASER_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_X: [f32; 8] = [0.0; 8];
static mut MINI_LASER_Y: [f32; 8] = [0.0; 8];
static mut MINI_LASER_VX: [f32; 8] = [0.0; 8];

// Variablen für Final Smash (Explosion in der Mitte + 10 Sekunden Witch-Time)
static mut FINAL_TRIGGERED: [bool; 8] = [false; 8];
static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];

// ==================== HAUPT-STEUERUNG ====================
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

        // --- 0. SCHWEBE-POSE-FIX FÜR DAS 3D-MODELL ---
        if status_kind == *FIGHTER_STATUS_KIND_GUARD
            || status_kind == *FIGHTER_STATUS_KIND_GUARD_ON
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HOLD
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW
            || status_kind == *FIGHTER_STATUS_KIND_FINAL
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
        } else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD {
            // Ladezeit beim Gedrückthalten von Forward Smash mitzählen
            FSMASH_CHARGE[entry_id] += 1;
            if FSMASH_CHARGE[entry_id] % 8 == 0 {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.0 + (FSMASH_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
            }
        } else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
            // --- FORWARD SMASH: 2 Stufen je nach Aufladung! ---
            if frame >= 10.0 && !SMASH_TRIGGERED[entry_id] {
                SMASH_TRIGGERED[entry_id] = true;
                let lr = PostureModule::lr(fighter.module_accessor);
                let pos = PostureModule::pos(fighter.module_accessor);

                if FSMASH_CHARGE[entry_id] >= 35 {
                    // VOLLE AUFLADUNG: 3 Sekunden (180 Frames) dunkler Multi-Hit Dauer-Strahl!
                    LASER_BEAM_TIMER[entry_id] = 180;
                    macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
                } else {
                    // KURZE AUFLADUNG: Schneller kleiner Laser-Schuss nach vorne!
                    MINI_LASER_ACTIVE[entry_id] = true;
                    MINI_LASER_TIMER[entry_id] = 35;
                    MINI_LASER_X[entry_id] = (*pos).x + (lr * 8.0);
                    MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
                    MINI_LASER_VX[entry_id] = lr * 3.8;
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
                }
                FSMASH_CHARGE[entry_id] = 0;
            }
        } else {
            SMASH_TRIGGERED[entry_id] = false;
            if status_kind != *FIGHTER_STATUS_KIND_ATTACK_S4_START {
                FSMASH_CHARGE[entry_id] = 0;
            }
        }

        // --- AKTIVER FORWARD-SMASH KLEINER LASER (Kurze Aufladung) ---
        if MINI_LASER_ACTIVE[entry_id] && MINI_LASER_TIMER[entry_id] > 0 {
            MINI_LASER_TIMER[entry_id] -= 1;
            MINI_LASER_X[entry_id] += MINI_LASER_VX[entry_id];

            let my_pos = PostureModule::pos(fighter.module_accessor);
            let rel_x = MINI_LASER_X[entry_id] - (*my_pos).x;
            let rel_y = MINI_LASER_Y[entry_id] - (*my_pos).y;
            let lr = PostureModule::lr(fighter.module_accessor);
            let local_z = rel_x * lr;

            macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
            macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 9.0, 361, 80, 0, 30, 4.0, 0.0, rel_y, local_z, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);

            if MINI_LASER_TIMER[entry_id] == 0 {
MINI_LASER_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- AKTIVER FORWARD-SMASH 3-SEKUNDEN-DAUERSTRAHL (Volle Aufladung) ---
if LASER_BEAM_TIMER[entry_id] > 0 {
LASER_BEAM_TIMER[entry_id] -= 1;
// Strahl-Effekte entlang einer langen Linie (Z = 10 bis 55)
if LASER_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..6 {
let z_pos = (step as f32) * 9.5;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, z_pos, 0.0, 0.0, 0.0, 1.35, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
// Schnelle Multi-Hits alle 5 Frames, letzter Frame schleudert stark weg!
if LASER_BEAM_TIMER[entry_id] == 1 {
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 8.0, 42, 110, 0, 55, 6.5, 0.0, 6.0, 8.0, Some(0.0), Some(6.0), Some(52.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if LASER_BEAM_TIMER[entry_id] % 5 == 0 {
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 1.6, 361, 15, 0, 12, 5.5, 0.0, 6.0, 8.0, Some(0.0), Some(6.0), Some(52.0), 0.3, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if LASER_BEAM_TIMER[entry_id] % 5 == 2 {
AttackModule::clear(fighter.module_accessor, 8, false);
}
if LASER_BEAM_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- 2. NEUTRAL B (Aufladen + wandernde Schockwelle / Luft-Sterne) ---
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
let charge_bonus = NEUTRAL_B_CHARGE[entry_id] as f32 / 60.0;
NEUTRAL_B_CHARGE[entry_id] = 0;
SPECIAL_COOLDOWN[entry_id] = 22;
WAVE_TIMER[entry_id] = 18;
WAVE_IS_AIR[entry_id] = is_air;
WAVE_POWER[entry_id] = charge_bonus;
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
// --- AKTIVE NEUTRAL-B-WELLE ---
if WAVE_TIMER[entry_id] > 0 {
WAVE_TIMER[entry_id] -= 1;
let p = WAVE_POWER[entry_id];
WAVE_STEP[entry_id] += 2.2 + (p * 1.4);
let dist = WAVE_STEP[entry_id];
let dmg = 12.0 + (p * 14.0);
let size = 5.5 + (p * 4.5);
if WAVE_IS_AIR[entry_id] {
if WAVE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, dist, 0.0, 0.0, 0.0, 1.1 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, -dist, 0.0, 0.0, 0.0, 1.1 + p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), dmg, 361, 88, 0, 35, size, 0.0, 6.0, dist, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), dmg, 361, 88, 0, 35, size, 0.0, 6.0, -dist, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else {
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
// --- 3. SIDE B (Aufladbares Dark-Arrow-Projektil: Boden geradeaus, Luft 45° nach unten!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S {
KineticModule::clear_speed_all(fighter.module_accessor);
if is_air {
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: -0.2, z: 0.0 });
}
if is_holding_b && SIDE_B_CHARGE[entry_id] < 60 {
SIDE_B_CHARGE[entry_id] += 1;
if SIDE_B_CHARGE[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 0.9 + (SIDE_B_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
let stacks = DARK_ARROW_STACKS[entry_id] as f32;
DARK_ARROW_STACKS[entry_id] = 0;
let total_power = (SIDE_B_CHARGE[entry_id] as f32 / 60.0) + (stacks * 0.5);
SIDE_B_CHARGE[entry_id] = 0;
ARROW_ACTIVE[entry_id] = true;
ARROW_TIMER[entry_id] = 45;
ARROW_X[entry_id] = (*pos).x + (lr * 8.0);
ARROW_Y[entry_id] = (*pos).y + 6.0;
ARROW_POWER[entry_id] = total_power;
let speed = 2.6 + (total_power * 0.8);
if is_air {
ARROW_VX[entry_id] = lr * speed * 0.707;
ARROW_VY[entry_id] = -speed * 0.707;
} else {
ARROW_VX[entry_id] = lr * speed;
ARROW_VY[entry_id] = 0.0;
}
if is_air {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
} else {
SIDE_B_CHARGE[entry_id] = 0;
}
// --- AKTIVES SIDE-B DARK-ARROW-PROJEKTIL BEWEGEN ---
if ARROW_ACTIVE[entry_id] && ARROW_TIMER[entry_id] > 0 {
ARROW_TIMER[entry_id] -= 1;
ARROW_X[entry_id] += ARROW_VX[entry_id];
ARROW_Y[entry_id] += ARROW_VY[entry_id];
let my_pos = PostureModule::pos(fighter.module_accessor);
let rel_x = ARROW_X[entry_id] - (*my_pos).x;
let rel_y = ARROW_Y[entry_id] - (*my_pos).y;
let lr = PostureModule::lr(fighter.module_accessor);
let local_z = rel_x * lr;
let p = ARROW_POWER[entry_id];
let dmg = 10.0 + (p * 8.0);
let radius = 4.2 + (p * 2.5);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 1.0 + (p * 0.6), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 40, 92, 0, 40, radius, 0.0, rel_y, local_z, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
if ARROW_TIMER[entry_id] == 0 {
ARROW_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 7, false);
}
}
// --- 4. UP B (Dark Teleport) ---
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
// --- 5. DOWN B (Aufladen: Weiter nach links & rechts + schrumpfende Hitbox!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
KineticModule::clear_speed_all(fighter.module_accessor);
if is_holding_b && DOWN_B_CHARGE[entry_id] < 60 {
DOWN_B_CHARGE[entry_id] += 1;
if DOWN_B_CHARGE[entry_id] % 10 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
let charge_ratio = DOWN_B_CHARGE[entry_id] as f32 / 60.0;
let total_frames = 180 + (DOWN_B_CHARGE[entry_id] * 4);
ORBIT_ARROW_TIMER[entry_id] = total_frames;
ORBIT_MAX_TIMER[entry_id] = total_frames;
ORBIT_MAX_RADIUS[entry_id] = 12.0 + (charge_ratio * 16.0);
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
let progress = 1.0 - (ORBIT_ARROW_TIMER[entry_id] as f32 / ORBIT_MAX_TIMER[entry_id].max(1) as f32);
let current_radius = 8.0 + progress * (ORBIT_MAX_RADIUS[entry_id] - 8.0);
let hitbox_size = (6.5 - (progress * 4.5)).max(1.8);
let effect_scale = (1.3 - (progress * 0.8)).max(0.45);
let offset_z = ORBIT_ANGLE[entry_id].cos() * current_radius;
let offset_y = 6.0 + ORBIT_ANGLE[entry_id].sin() * 3.5;
if ORBIT_ARROW_TIMER[entry_id] % 3 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, offset_y, offset_z, 0.0, 0.0, 0.0, effect_scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
if ORBIT_ARROW_TIMER[entry_id] % 6 == 0 {
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 3.0, 361, 30, 0, 20, hitbox_size, 0.0, offset_y, offset_z, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
} else if ORBIT_ARROW_TIMER[entry_id] % 6 == 3 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
}
// --- 6. FINAL SMASH (In die Mitte der Stage + riesige Explosion + 10 Sek. Witch Time!) ---
if status_kind == *FIGHTER_STATUS_KIND_FINAL {
KineticModule::clear_speed_all(fighter.module_accessor);
if !FINAL_TRIGGERED[entry_id] {
FINAL_TRIGGERED[entry_id] = true;
// Teleportiert den Dark Star ins Zentrum über der Stage (x=0, y=28)
PostureModule::set_pos(fighter.module_accessor, &Vector3f { x: 0.0, y: 28.0, z: 0.0 });
// Riesige dunkle Nova-Explosion über die ganze Stage
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 3.8, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 4.5, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
// Trifft alle Gegner im Umkreis & aktiviert 10 Sekunden (600 Frames) Witch-Time!
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 22.0, 80, 60, 0, 45, 65.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
WITCH_TIME_TIMER[entry_id] = 600; // 10 Sekunden Verlangsamung!
}
if frame >= 15.0 {
AttackModule::clear(fighter.module_accessor, 9, false);
}
if frame >= 28.0 {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
FINAL_TRIGGERED[entry_id] = false;
}
// --- AKTIVE 10-SEKUNDEN WITCH TIME (Verlangsamt Gegner nach Final Smash) ---
if WITCH_TIME_TIMER[entry_id] > 0 {
WITCH_TIME_TIMER[entry_id] -= 1;
// Verlangsamt die gesamte Spielwelt außer dem Dark Star auf 35% Tempo!
SlowModule::set_whole(fighter.module_accessor, 3, 2);
if WITCH_TIME_TIMER[entry_id] % 15 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
}
if WITCH_TIME_TIMER[entry_id] == 0 {
SlowModule::clear_whole(fighter.module_accessor);
}
}
}
}
pub fn install() {
Agent::new("purin")
.on_line(Main, purin_frame)
.install();
}
