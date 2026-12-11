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
static mut SMASH_TIMER: [i32; 8] = [0; 8];
static mut SMASH_CHARGE: [i32; 8] = [0; 8];
static mut GROUND_A_TRIGGERED: [bool; 8] = [false; 8];
static mut GROUND_A_TIMER: [i32; 8] = [0; 8];
static mut NEUTRAL_B_CHARGE: [i32; 8] = [0; 8];
static mut SIDE_B_CHARGE: [i32; 8] = [0; 8];
static mut DOWN_B_CHARGE: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];
static mut WAVE_TIMER: [i32; 8] = [0; 8];
static mut WAVE_POWER: [f32; 8] = [0.0; 8];
static mut WAVE_STEP: [f32; 8] = [0.0; 8];
static mut ARROW_ACTIVE: [bool; 8] = [false; 8];
static mut ARROW_TIMER: [i32; 8] = [0; 8];
static mut ARROW_X: [f32; 8] = [0.0; 8];
static mut ARROW_Y: [f32; 8] = [0.0; 8];
static mut ARROW_VX: [f32; 8] = [0.0; 8];
static mut ARROW_VY: [f32; 8] = [0.0; 8];
static mut ARROW_POWER: [f32; 8] = [0.0; 8];
static mut AIR_DB_WINDUP: [i32; 8] = [0; 8];
static mut AIR_DIVE_ACTIVE: [bool; 8] = [false; 8];
static mut AIR_DIVE_TIMER: [i32; 8] = [0; 8];
static mut FSMASH_CHARGE: [i32; 8] = [0; 8];
static mut LASER_BEAM_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_ACTIVE: [bool; 8] = [false; 8];
static mut MINI_LASER_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_X: [f32; 8] = [0.0; 8];
static mut MINI_LASER_Y: [f32; 8] = [0.0; 8];
static mut MINI_LASER_VX: [f32; 8] = [0.0; 8];
static mut MINI_LASER_DMG: [f32; 8] = [8.0; 8];
static mut POISON_TIMER: [i32; 8] = [0; 8];
static mut POISON_X: [f32; 8] = [0.0; 8];
static mut POISON_Y: [f32; 8] = [0.0; 8];
static mut USMASH_SMOKE_TIMER: [i32; 8] = [0; 8];
static mut USMASH_SMOKE_X: [f32; 8] = [0.0; 8];
static mut USMASH_SMOKE_Y: [f32; 8] = [0.0; 8];
static mut FINAL_TRIGGERED: [bool; 8] = [false; 8];
static mut FINAL_TIMER: [i32; 8] = [0; 8];
static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];
static mut CURRENT_AERIAL: [i32; 8] = [0; 8];
static mut AERIAL_TIMER: [i32; 8] = [0; 8];
static mut AERIAL_TRIGGERED: [bool; 8] = [false; 8];
static mut DAIR_COOLDOWN: [i32; 8] = [0; 8];
static mut RNG_TICK: [u64; 8] = [0; 8];
static mut THROW_TIMER: [i32; 8] = [0; 8];
static mut THROW_TRIGGERED: [bool; 8] = [false; 8];
static mut DK_CARRY_ACTIVE: [bool; 8] = [false; 8];
static mut DK_CARRY_TIMER: [i32; 8] = [0; 8];
static mut DK_CARRY_TARGET: [u32; 8] = [999; 8];
static mut UTHROW_LASER_TIMER: [i32; 8] = [0; 8];
static mut CURSE_DOT_TIMER: [i32; 8] = [0; 8];

unsafe extern "C" fn purin_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }
        RNG_TICK[entry_id] = (RNG_TICK[entry_id] + 37) % 360;
        if DAIR_COOLDOWN[entry_id] > 0 {
            DAIR_COOLDOWN[entry_id] -= 1;
        }
        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_b = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);

        // --- LUFTANGRIFFE ERKENNEN ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR {
            if CURRENT_AERIAL[entry_id] == 0 {
                if motion_kind == hash40("attack_air_hi") {
                    CURRENT_AERIAL[entry_id] = 1;
                } else if motion_kind == hash40("attack_air_lw") {
                    CURRENT_AERIAL[entry_id] = 2;
                } else if motion_kind == hash40("attack_air_f") {
                    CURRENT_AERIAL[entry_id] = 3;
                } else if motion_kind == hash40("attack_air_b") {
                    CURRENT_AERIAL[entry_id] = 4;
                } else if motion_kind == hash40("attack_air_n") {
                    CURRENT_AERIAL[entry_id] = 5;
                }
            }
        } else {
            CURRENT_AERIAL[entry_id] = 0;
            AERIAL_TIMER[entry_id] = 0;
            AERIAL_TRIGGERED[entry_id] = false;
        }

        // --- 0. SCHWEBE-POSE-FIX (exakt wie in deinem Backup!) ---
        if status_kind == *FIGHTER_STATUS_KIND_GUARD
            || status_kind == *FIGHTER_STATUS_KIND_GUARD_ON
            || status_kind == *FIGHTER_STATUS_KIND_JUMP
            || status_kind == *FIGHTER_STATUS_KIND_JUMP_AERIAL
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_100
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HOLD
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL
            || status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S
            || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW
            || status_kind == *FIGHTER_STATUS_KIND_THROW
            || status_kind == *FIGHTER_STATUS_KIND_FINAL
            || AIR_DIVE_ACTIVE[entry_id]
            || AIR_DB_WINDUP[entry_id] > 0
        {
            let target_motion = if is_air { Hash40::new("fall") } else { Hash40::new("wait_1") };
            if MotionModule::motion_kind(fighter.module_accessor) != target_motion.hash {
                MotionModule::change_motion(fighter.module_accessor, target_motion, 0.0, 1.0, false, 0.0, false, false);
            }
        }

        // --- ALLE 5 LUFTANGRIFFE ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR && CURRENT_AERIAL[entry_id] != 0 {
            AERIAL_TIMER[entry_id] += 1;
            if AERIAL_TIMER[entry_id] == 6 && !AERIAL_TRIGGERED[entry_id] {
                AERIAL_TRIGGERED[entry_id] = true;
                let lr = PostureModule::lr(fighter.module_accessor);
                let pos = PostureModule::pos(fighter.module_accessor);
                if CURRENT_AERIAL[entry_id] == 1 {
                    // UP AIR: Kein Spike mehr -> normaler Aufwärts-Schlag (80°)!
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 22, 0, 0, 0, 0, 2.3, 0, 0, 0, 0, 0, 0, true);
                    macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 9.5, 80, 75, 0, 32, 11.5, 0.0, 22.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                } else if CURRENT_AERIAL[entry_id] == 2 {
                    // DOWN AIR: Stage-Explosion (10% Schaden)
                    if DAIR_COOLDOWN[entry_id] == 0 {
                        DAIR_COOLDOWN[entry_id] = 1800;
                        macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 4.2, 0, 0, 0, 0, 0, 0, true);
                        macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 3.5, 0, 0, 0, 0, 0, 0, true);
                        macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
                        macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 10.0, 270, 50, 0, 24, 130.0, 0.0, 6.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                    } else {
                        macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
                    }
                } else if CURRENT_AERIAL[entry_id] == 3 {
                    // FORWARD AIR: Jetzt 9% Schaden!
                    let random_angle = RNG_TICK[entry_id];
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 12, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
                    macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 9.0, random_angle, 85, 0, 38, 6.5, 0.0, 6.0, 12.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                } else if CURRENT_AERIAL[entry_id] == 4 {
                    // BACK AIR (8% Mini-Laser nach hinten)
PostureModule::reverse_lr(fighter.module_accessor);
PostureModule::update_rot_y_lr(fighter.module_accessor);
let new_lr = -lr;
MINI_LASER_ACTIVE[entry_id] = true;
MINI_LASER_TIMER[entry_id] = 35;
MINI_LASER_X[entry_id] = (*pos).x + (new_lr * 8.0);
MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
MINI_LASER_VX[entry_id] = new_lr * 3.8;
MINI_LASER_DMG[entry_id] = 8.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
} else if CURRENT_AERIAL[entry_id] == 5 {
// NEUTRAL AIR (unverändert gelassen!)
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 6.0, 361, 10, 0, 10, 13.5, 0.0, 6.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
}
}
if CURRENT_AERIAL[entry_id] == 5 && AERIAL_TIMER[entry_id] >= 6 && AERIAL_TIMER[entry_id] <= 15 {
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 90 {
WITCH_TIME_TIMER[entry_id] = 90;
}
}
}
if AERIAL_TIMER[entry_id] == 14 {
AttackModule::clear(fighter.module_accessor, 1, false);
}
if AERIAL_TIMER[entry_id] >= 20 {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
}
// --- JAB (7% kleine Schockwelle) + BODEN-A-ATTACKEN ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK || status_kind == *FIGHTER_STATUS_KIND_ATTACK_100 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 4 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 4, 0, 0, 0, 1.35, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 7.0, 45, 55, 0, 32, 8.5, 0.0, 6.0, 3.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] == 9 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
if GROUND_A_TIMER[entry_id] >= 14 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] >= 4 && GROUND_A_TIMER[entry_id] <= 12 {
let lr = PostureModule::lr(fighter.module_accessor);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: lr * 2.5, y: 0.0, z: 0.0 });
if GROUND_A_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 4, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
}
if !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 10.5, 55, 82, 0, 40, 7.5, 0.0, 6.0, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if GROUND_A_TIMER[entry_id] == 13 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
if GROUND_A_TIMER[entry_id] >= 20 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
POISON_TIMER[entry_id] = 300;
POISON_X[entry_id] = (*pos).x + (lr * 12.0);
POISON_Y[entry_id] = (*pos).y + 6.0;
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 6, 12, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3 {
// FORWARD TILT: Jetzt 8% Schaden!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
MINI_LASER_ACTIVE[entry_id] = true;
MINI_LASER_TIMER[entry_id] = 45;
MINI_LASER_X[entry_id] = (*pos).x + (lr * 8.0);
MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
MINI_LASER_VX[entry_id] = lr * 3.5;
MINI_LASER_DMG[entry_id] = 8.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
for h in 1..4 {
let y_pos = (h as f32) * 5.0;
let scale = 1.3 - (h as f32 * 0.25);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, y_pos, 11, 0, 0, 0, scale, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, y_pos, -11, 0, 0, 0, scale, 0, 0, 0, 0, 0, 0, true);
}
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 8.5, 85, 78, 0, 35, 4.5, 0.0, 2.0, 11.0, Some(0.0), Some(16.0), Some(11.0), 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 8.5, 85, 78, 0, 35, 4.5, 0.0, 2.0, -11.0, Some(0.0), Some(16.0), Some(-11.0), 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] == 12 {
AttackModule::clear(fighter.module_accessor, 2, false);
AttackModule::clear(fighter.module_accessor, 3, false);
}
if GROUND_A_TIMER[entry_id] >= 18 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
GROUND_A_TRIGGERED[entry_id] = false;
GROUND_A_TIMER[entry_id] = 0;
}
// --- AKTIVE DOWN-TILT GIFTWOLKE ---
if POISON_TIMER[entry_id] > 0 {
POISON_TIMER[entry_id] -= 1;
let my_pos = PostureModule::pos(fighter.module_accessor);
let rel_x = POISON_X[entry_id] - (*my_pos).x;
let rel_y = POISON_Y[entry_id] - (*my_pos).y;
let lr = PostureModule::lr(fighter.module_accessor);
let local_z = rel_x * lr;
if POISON_TIMER[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 1.6, 2.0, 2.0, 2.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 0.9, 3.0, 3.0, 3.0, 0.0, 0.0, 0.0, true);
}
if POISON_TIMER[entry_id] % 12 == 0 {
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 1.5, 361, 0, 0, 0, 8.5, 0.0, rel_y, local_z, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if POISON_TIMER[entry_id] % 12 == 3 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
if POISON_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
}
if SPECIAL_COOLDOWN[entry_id] > 0 {
SPECIAL_COOLDOWN[entry_id] -= 1;
if SPECIAL_COOLDOWN[entry_id] == 15 {
AttackModule::clear(fighter.module_accessor, 0, false);
}
}
// --- 1. UP SMASH (8%->16% + Schadens-Rauchwolke), DOWN SMASH (8%->18%) & FORWARD SMASH (9% Laser, stehen bleiben) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD {
if SMASH_CHARGE[entry_id] < 60 {
SMASH_CHARGE[entry_id] += 1;
}
}
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 10 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
let p = SMASH_CHARGE[entry_id] as f32 / 60.0;
SMASH_CHARGE[entry_id] = 0;
let dmg = 8.0 + (p * 8.0); // 8% unaufgeladen -> 16% voll aufgeladen!
let pos = PostureModule::pos(fighter.module_accessor);
USMASH_SMOKE_TIMER[entry_id] = 180; // Hinterlässt 3s lang Schadens-Rauchwolke!
USMASH_SMOKE_X[entry_id] = (*pos).x;
USMASH_SMOKE_Y[entry_id] = (*pos).y + 14.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 88, 86, 0, 38, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if SMASH_TIMER[entry_id] == 16 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
if SMASH_TIMER[entry_id] >= 24 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4 {
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 11 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
let p = SMASH_CHARGE[entry_id] as f32 / 60.0;
SMASH_CHARGE[entry_id] = 0;
let dmg = 8.0 + (p * 10.0); // 8% unaufgeladen -> 18% voll aufgeladen!
if DARK_ARROW_STACKS[entry_id] < 3 {
DARK_ARROW_STACKS[entry_id] += 1;
}
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), dmg, 35, 86, 0, 38, 7.5, 0.0, 6.0, 11.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), dmg, 145, 86, 0, 38, 7.5, 0.0, 6.0, -11.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if SMASH_TIMER[entry_id] == 16 {
AttackModule::clear(fighter.module_accessor, 2, false);
AttackModule::clear(fighter.module_accessor, 3, false);
}
if SMASH_TIMER[entry_id] >= 24 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD {
FSMASH_CHARGE[entry_id] += 1;
if FSMASH_CHARGE[entry_id] % 8 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.0 + (FSMASH_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 10 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
if FSMASH_CHARGE[entry_id] >= 35 {
LASER_BEAM_TIMER[entry_id] = 180;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
} else {
MINI_LASER_ACTIVE[entry_id] = true;
MINI_LASER_TIMER[entry_id] = 35;
MINI_LASER_X[entry_id] = (*pos).x + (lr * 8.0);
MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
MINI_LASER_VX[entry_id] = lr * 3.8;
MINI_LASER_DMG[entry_id] = 9.0; // Forward Smash Strahl macht 9% Schaden!
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
}
FSMASH_CHARGE[entry_id] = 0;
}
if SMASH_TIMER[entry_id] >= 22 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
SMASH_TRIGGERED[entry_id] = false;
SMASH_TIMER[entry_id] = 0;
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_S4_START {
FSMASH_CHARGE[entry_id] = 0;
}
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_START {
SMASH_CHARGE[entry_id] = 0;
}
}
// --- AKTIVE UP-SMASH RAUCHWOLKE (macht Schaden beim Reinlaufen) ---
if USMASH_SMOKE_TIMER[entry_id] > 0 {
USMASH_SMOKE_TIMER[entry_id] -= 1;
let my_pos = PostureModule::pos(fighter.module_accessor);
let rel_x = USMASH_SMOKE_X[entry_id] - (*my_pos).x;
let rel_y = USMASH_SMOKE_Y[entry_id] - (*my_pos).y;
let lr = PostureModule::lr(fighter.module_accessor);
let local_z = rel_x * lr;
if USMASH_SMOKE_TIMER[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 1.8, 2.0, 2.0, 2.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 0.0, 0.0, 0.0, true);
}
if USMASH_SMOKE_TIMER[entry_id] % 12 == 0 {
macros::ATTACK(fighter, 10, 0, Hash40::new("top"), 1.6, 80, 15, 0, 12, 9.5, 0.0, rel_y, local_z, None, None, None, 0.2, 0.3, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if USMASH_SMOKE_TIMER[entry_id] % 12 == 4 {
AttackModule::clear(fighter.module_accessor, 10, false);
}
if USMASH_SMOKE_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 10, false);
}
}
// --- AKTIVER KLEINER LASER (8% bei F-Tilt/Bair, 9% bei F-Smash) ---
if MINI_LASER_ACTIVE[entry_id] && MINI_LASER_TIMER[entry_id] > 0 {
MINI_LASER_TIMER[entry_id] -= 1;
MINI_LASER_X[entry_id] += MINI_LASER_VX[entry_id];
let my_pos = PostureModule::pos(fighter.module_accessor);
let rel_x = MINI_LASER_X[entry_id] - (*my_pos).x;
let rel_y = MINI_LASER_Y[entry_id] - (*my_pos).y;
let lr = PostureModule::lr(fighter.module_accessor);
let local_z = rel_x * lr;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), MINI_LASER_DMG[entry_id], 361, 78, 0, 30, 4.0, 0.0, rel_y, local_z, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if MINI_LASER_TIMER[entry_id] == 0 {
MINI_LASER_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- AKTIVER 3-SEKUNDEN-DAUERSTRAHL (Dark Star bleibt stehen, solange Strahl läuft!) ---
if LASER_BEAM_TIMER[entry_id] > 0 {
LASER_BEAM_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if LASER_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..6 {
let z_pos = (step as f32) * 9.5;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, z_pos, 0.0, 0.0, 0.0, 1.35, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if LASER_BEAM_TIMER[entry_id] == 1 {
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 9.0, 42, 95, 0, 45, 6.5, 0.0, 6.0, 8.0, Some(0.0), Some(6.0), Some(52.0), 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if LASER_BEAM_TIMER[entry_id] % 20 == 0 {
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 1.0, 361, 15, 0, 12, 5.5, 0.0, 6.0, 8.0, Some(0.0), Some(6.0), Some(52.0), 0.3, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if LASER_BEAM_TIMER[entry_id] % 20 == 4 {
AttackModule::clear(fighter.module_accessor, 8, false);
}
if LASER_BEAM_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- 2. NEUTRAL B (Stehen bleiben + nach vorne wachsende Schockwelle, endet kurz vor Gegner, ~20% voll aufgeladen!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N
|| status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HOLD
|| status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL
|| status_kind == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR
{
KineticModule::clear_speed_all(fighter.module_accessor);
if is_holding_b && NEUTRAL_B_CHARGE[entry_id] < 60 {
NEUTRAL_B_CHARGE[entry_id] += 1;
if NEUTRAL_B_CHARGE[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 4, 0, 0, 0, 0.9 + (NEUTRAL_B_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
let charge_bonus = NEUTRAL_B_CHARGE[entry_id] as f32 / 60.0;
NEUTRAL_B_CHARGE[entry_id] = 0;
SPECIAL_COOLDOWN[entry_id] = 24;
WAVE_TIMER[entry_id] = 15; // Begrenzte Reichweite nach vorne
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
// --- AKTIVE NEUTRAL-B-SCHOCKWELLE (wird nach vorne hin immer größer, ~20% Multi-Hit) ---
if WAVE_TIMER[entry_id] > 0 {
WAVE_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
let p = WAVE_POWER[entry_id];
let progress = (15 - WAVE_TIMER[entry_id]) as f32 / 15.0; // 0.0 -> 1.0
WAVE_STEP[entry_id] += 1.6;
let dist = WAVE_STEP[entry_id];
let scale = (1.0 + progress * 2.2) * (0.85 + p * 0.4);
let size = (4.5 + progress * 8.5) * (0.85 + p * 0.35);
if WAVE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.5, dist, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0.0, 3.0, dist, 0.0, 0.0, 0.0, scale * 0.85, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
// Trifft 5x (alle 3 Frames): unaufgeladen ~10%, voll aufgeladen ~20% Schaden!
if WAVE_TIMER[entry_id] % 3 == 0 {
let tick_dmg = 2.0 + (p * 2.0);
let is_last = WAVE_TIMER[entry_id] <= 3;
let kbg = if is_last { 88 } else { 15 };
let bkb = if is_last { 42 } else { 12 };
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), tick_dmg, 45, kbg, 0, bkb, size, 0.0, 6.5, dist, None, None, None, 0.4, 0.6, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if WAVE_TIMER[entry_id] % 3 == 1 {
AttackModule::clear(fighter.module_accessor, 5, false);
}
if WAVE_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 5, false);
}
}
// --- 3. SIDE B (Boden & Luft: Größere Hitbox, 9% unaufgeladen -> 18% voll aufgeladen!) ---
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
let total_power = ((SIDE_B_CHARGE[entry_id] as f32 / 60.0) + (stacks * 0.35)).min(1.0);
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
// --- AKTIVES SIDE-B PROJEKTIL (9% -> 18%, größere Hitbox) ---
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
let dmg = 9.0 + (p * 9.0); // 9% unaufgeladen -> 18% voll aufgeladen!
let radius = 6.2 + (p * 2.5); // Etwas größere Hitbox!
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 1.2 + (p * 0.6), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), dmg, 40, 88, 0, 38, radius, 0.0, rel_y, local_z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
if ARROW_TIMER[entry_id] == 0 {
ARROW_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 7, false);
}
}
// --- 4. UP B (360° Richtungs-Teleport - unverändert!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 25;
let mut stick_x = ControlModule::get_stick_x(fighter.module_accessor);
let mut stick_y = ControlModule::get_stick_y(fighter.module_accessor);
let mag = (stick_x * stick_x + stick_y * stick_y).sqrt();
if mag < 0.2 {
stick_x = 0.0;
stick_y = 1.0;
} else {
stick_x /= mag;
stick_y /= mag;
}
let teleport_dist = 56.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
let pos = PostureModule::pos(fighter.module_accessor);
PostureModule::set_pos(fighter.module_accessor, &Vector3f {
x: (*pos).x + (stick_x * teleport_dist),
y: (*pos).y + (stick_y * teleport_dist),
z: (*pos).z
});
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 11.0, 75, 85, 0, 45, 9.5, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL_SPECIAL, true);
}
// --- 5. DOWN B (Boden: Orbit-Pfeil | Luft: 0,5s Warte-Pose -> Lila Sturzflug + Explosion!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
if is_air {
if SPECIAL_COOLDOWN[entry_id] == 0 && AIR_DB_WINDUP[entry_id] == 0 && !AIR_DIVE_ACTIVE[entry_id] {
SPECIAL_COOLDOWN[entry_id] = 35;
AIR_DB_WINDUP[entry_id] = 30; // 0,5 Sekunden warten & nach vorne ausrichten!
DOWN_B_CHARGE[entry_id] = 0;
KineticModule::clear_speed_all(fighter.module_accessor);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
KineticModule::clear_speed_all(fighter.module_accessor);
if is_holding_b && DOWN_B_CHARGE[entry_id] < 60 {
DOWN_B_CHARGE[entry_id] += 1;
if DOWN_B_CHARGE[entry_id] % 10 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
let total_frames = 180 + (DOWN_B_CHARGE[entry_id] * 4);
let charge_ratio = DOWN_B_CHARGE[entry_id] as f32 / 60.0;
DOWN_B_CHARGE[entry_id] = 0;
ORBIT_ARROW_TIMER[entry_id] = total_frames;
ORBIT_MAX_TIMER[entry_id] = total_frames;
ORBIT_MAX_RADIUS[entry_id] = 12.0 + (charge_ratio * 16.0);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
} else {
DOWN_B_CHARGE[entry_id] = 0;
}
// 0,5-Sekunden-Vorbereitung vor dem Luft-Sturzflug
if AIR_DB_WINDUP[entry_id] > 0 {
AIR_DB_WINDUP[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if AIR_DB_WINDUP[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 6, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
}
if AIR_DB_WINDUP[entry_id] == 0 {
AIR_DIVE_ACTIVE[entry_id] = true;
AIR_DIVE_TIMER[entry_id] = 60;
}
}
// --- AKTIVES LUFT-DOWN-B ---
if AIR_DIVE_ACTIVE[entry_id] {
AIR_DIVE_TIMER[entry_id] -= 1;
if is_air && AIR_DIVE_TIMER[entry_id] > 0 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: -3.8, z: 0.0 });
if AIR_DIVE_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
}
macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 11.0, 270, 80, 0, 35, 7.5, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else {
AIR_DIVE_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 1, false);
if !is_air {
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 13.0, 75, 92, 0, 45, 13.0, 0.0, 6.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
SPECIAL_COOLDOWN[entry_id] = 18;
}
}
} else if SPECIAL_COOLDOWN[entry_id] == 10 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
// --- ROTIERENDER BODEN-DOWN-B-PFEIL ---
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
// --- ALLE 4 TELEKINESE-WÜRFE (DK-Tragen, Up-Laser, Sephiroth-Teleport, Down-DoT) ---
if status_kind == *FIGHTER_STATUS_KIND_THROW {
THROW_TIMER[entry_id] += 1;
if THROW_TIMER[entry_id] == 3 && !THROW_TRIGGERED[entry_id] {
THROW_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
if motion_kind == hash40("throw_f") {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
DK_CARRY_ACTIVE[entry_id] = true;
DK_CARRY_TIMER[entry_id] = 110;
DK_CARRY_TARGET[entry_id] = obj_id;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
break;
}
}
} else if motion_kind == hash40("throw_hi") {
UTHROW_LASER_TIMER[entry_id] = 14;
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 6.0, 88, 70, 0, 45, 7.5, 0.0, 10.0, 6.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if motion_kind == hash40("throw_b") {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
PostureModule::set_pos(t_boma, &Vector3f {
x: (*pos).x - (lr * 11.0),
y: (*pos).y + 4.0,
z: (*pos).z
});
break;
}
}
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.9, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 11.0, 45, 92, 0, 42, 10.0, 0.0, 6.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if motion_kind == hash40("throw_lw") {
CURSE_DOT_TIMER[entry_id] = 180;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 4, 8, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 4.0, 75, 45, 0, 28, 8.5, 0.0, 4.0, 8.0, None, None, None, 0.7, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if THROW_TIMER[entry_id] == 10 {
AttackModule::clear(fighter.module_accessor, 9, false);
}
if THROW_TIMER[entry_id] >= 16 {
THROW_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
THROW_TRIGGERED[entry_id] = false;
THROW_TIMER[entry_id] = 0;
}
if DK_CARRY_ACTIVE[entry_id] {
DK_CARRY_TIMER[entry_id] -= 1;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
let t_boma = sv_battle_object::module_accessor(DK_CARRY_TARGET[entry_id]);
if !t_boma.is_null() {
KineticModule::clear_speed_all(t_boma);
PostureModule::set_pos(t_boma, &Vector3f {
x: (*pos).x + (lr * 7.0),
y: (*pos).y + 11.0,
z: (*pos).z
});
if DK_CARRY_TIMER[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 13, 7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
}
}
let throw_now = (DK_CARRY_TIMER[entry_id] < 95 && ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK))
|| DK_CARRY_TIMER[entry_id] <= 0;
if throw_now {
DK_CARRY_ACTIVE[entry_id] = false;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 10, 10, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 10.5, 42, 90, 0, 42, 11.0, 0.0, 10.0, 9.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
SPECIAL_COOLDOWN[entry_id] = 12;
}
} else if SPECIAL_COOLDOWN[entry_id] == 6 {
AttackModule::clear(fighter.module_accessor, 9, false);
}
if UTHROW_LASER_TIMER[entry_id] > 0 {
UTHROW_LASER_TIMER[entry_id] -= 1;
let step_y = 14.0 + ((14 - UTHROW_LASER_TIMER[entry_id]) as f32) * 3.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, step_y, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 10, 0, Hash40::new("top"), 5.0, 88, 85, 0, 35, 6.0, 0.0, step_y, 4.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
if UTHROW_LASER_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 10, false);
}
}
if CURSE_DOT_TIMER[entry_id] > 0 {
CURSE_DOT_TIMER[entry_id] -= 1;
if CURSE_DOT_TIMER[entry_id] % 30 == 0 {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
DamageModule::add_damage(t_boma, 2.0, 0);
}
}
}
}
// --- 6. FINAL SMASH ---
if status_kind == *FIGHTER_STATUS_KIND_FINAL {
FINAL_TIMER[entry_id] += 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if !FINAL_TRIGGERED[entry_id] {
FINAL_TRIGGERED[entry_id] = true;
PostureModule::set_pos(fighter.module_accessor, &Vector3f { x: 0.0, y: 24.0, z: 0.0 });
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 3.6, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_l"));
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 20.0, 80, 55, 0, 40, 36.0, 0.0, 6.0, 0.0, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if FINAL_TIMER[entry_id] <= 15 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
WITCH_TIME_TIMER[entry_id] = 600;
}
if FINAL_TIMER[entry_id] == 15 {
AttackModule::clear(fighter.module_accessor, 9, false);
}
if FINAL_TIMER[entry_id] >= 28 {
FINAL_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
FINAL_TRIGGERED[entry_id] = false;
FINAL_TIMER[entry_id] = 0;
}
// --- AKTIVE WITCH TIME ---
if WITCH_TIME_TIMER[entry_id] > 0 {
WITCH_TIME_TIMER[entry_id] -= 1;
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let target_boma = sv_battle_object::module_accessor(obj_id);
if !target_boma.is_null() && obj_id != my_id {
SlowModule::set(target_boma, 3, 2, 0, false, 0);
}
}
if WITCH_TIME_TIMER[entry_id] % 15 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
}
}
}
pub fn install() {
Agent::new("purin")
.on_line(Main, purin_frame)
.install();
}
