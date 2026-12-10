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
static mut NEUTRAL_B_CHARGE: [i32; 8] = [0; 8];
static mut SIDE_B_CHARGE: [i32; 8] = [0; 8];
static mut DOWN_B_CHARGE: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];

static mut WAVE_TIMER: [i32; 8] = [0; 8];
static mut WAVE_IS_AIR: [bool; 8] = [false; 8];
static mut WAVE_POWER: [f32; 8] = [0.0; 8];
static mut WAVE_STEP: [f32; 8] = [0.0; 8];

static mut ARROW_ACTIVE: [bool; 8] = [false; 8];
static mut ARROW_TIMER: [i32; 8] = [0; 8];
static mut ARROW_X: [f32; 8] = [0.0; 8];
static mut ARROW_Y: [f32; 8] = [0.0; 8];
static mut ARROW_VX: [f32; 8] = [0.0; 8];
static mut ARROW_VY: [f32; 8] = [0.0; 8];
static mut ARROW_POWER: [f32; 8] = [0.0; 8];

static mut FSMASH_CHARGE: [i32; 8] = [0; 8];
static mut LASER_BEAM_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_ACTIVE: [bool; 8] = [false; 8];
static mut MINI_LASER_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_X: [f32; 8] = [0.0; 8];
static mut MINI_LASER_Y: [f32; 8] = [0.0; 8];
static mut MINI_LASER_VX: [f32; 8] = [0.0; 8];

static mut FINAL_TRIGGERED: [bool; 8] = [false; 8];
static mut FINAL_TIMER: [i32; 8] = [0; 8];
static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];
static mut WITCH_TARGET_ID: [u32; 8] = [0; 8];

// ==================== HAUPT-STEUERUNG ====================
unsafe extern "C" fn purin_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }

        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_b = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);

        // --- 0. SCHWEBE-POSE-FIX ---
        if status_kind == *FIGHTER_STATUS_KIND_GUARD
            || status_kind == *FIGHTER_STATUS_KIND_GUARD_ON
            || status_kind == *FIGHTER_STATUS_KIND_JUMP
            || status_kind == *FIGHTER_STATUS_KIND_JUMP_AERIAL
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

        // --- 1. UP SMASH, DOWN SMASH & FORWARD SMASH ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
            SMASH_TIMER[entry_id] += 1;
            if SMASH_TIMER[entry_id] >= 10 && !SMASH_TRIGGERED[entry_id] {
                SMASH_TRIGGERED[entry_id] = true;
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 14.0, 88, 95, 0, 45, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
            }
            if SMASH_TIMER[entry_id] >= 16 {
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
                if DARK_ARROW_STACKS[entry_id] < 3 {
                    DARK_ARROW_STACKS[entry_id] += 1;
                }
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 13.0, 35, 90, 0, 40, 7.5, 0.0, 6.0, 11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 13.0, 145, 90, 0, 40, 7.5, 0.0, 6.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
            }
            if SMASH_TIMER[entry_id] >= 16 {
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
        }

        // --- AKTIVER FORWARD-SMASH KLEINER LASER ---
        if MINI_LASER_ACTIVE[entry_id] && MINI_LASER_TIMER[entry_id] > 0 {
            MINI_LASER_TIMER[entry_id] -= 1;
            MINI_LASER_X[entry_id] += MINI_LASER_VX[entry_id];

            let my_pos = PostureModule::pos(fighter.module_accessor);
            let rel_x = MINI_LASER_X[entry_id] - (*my_pos).x;
            let rel_y = MINI_LASER_Y[entry_id] - (*my_pos).y;
            let lr = PostureModule::lr(fighter.module_accessor);
            let local_z = rel_x * lr;

            macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
if WITCH_TIME_TIMER[entry_id] > 0 {
// Verlangsamt nur den Gegner auf 30% Tempo (Dark Star bewegt sich weiter mit 100% Tempo!)
SlowModule::set(target_boma, 3, 2, false);
if WITCH_TIME_TIMER[entry_id] % 15 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
} else {
SlowModule::clear(target_boma);
WITCH_TARGET_ID[entry_id] = 0;
}
}
}
}
}
pub fn install() {
Agent::new("purin")
.on_line(Main, purin_frame)
.install();
}
