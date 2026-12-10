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
static mut GROUND_A_TRIGGERED: [bool; 8] = [false; 8];
static mut GROUND_A_TIMER: [i32; 8] = [0; 8];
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
static mut AIR_TETHER_PHASE: [i32; 8] = [0; 8];
static mut AIR_TETHER_TIMER: [i32; 8] = [0; 8];
static mut AIR_TETHER_DROP_Y: [f32; 8] = [0.0; 8];
static mut AIR_TETHER_ANGLE: [f32; 8] = [0.0; 8];
static mut FSMASH_CHARGE: [i32; 8] = [0; 8];
static mut LASER_BEAM_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_ACTIVE: [bool; 8] = [false; 8];
static mut MINI_LASER_TIMER: [i32; 8] = [0; 8];
static mut MINI_LASER_X: [f32; 8] = [0.0; 8];
static mut MINI_LASER_Y: [f32; 8] = [0.0; 8];
static mut MINI_LASER_VX: [f32; 8] = [0.0; 8];
static mut POISON_TIMER: [i32; 8] = [0; 8];
static mut POISON_X: [f32; 8] = [0.0; 8];
static mut POISON_Y: [f32; 8] = [0.0; 8];
static mut FINAL_TRIGGERED: [bool; 8] = [false; 8];
static mut FINAL_TIMER: [i32; 8] = [0; 8];
static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];
static mut CURRENT_AERIAL: [i32; 8] = [0; 8]; // 1=Uair, 2=Dair, 3=Fair, 4=Bair, 5=Nair
static mut AERIAL_TIMER: [i32; 8] = [0; 8];
static mut AERIAL_TRIGGERED: [bool; 8] = [false; 8];
static mut DAIR_COOLDOWN: [i32; 8] = [0; 8];
static mut RNG_TICK: [u64; 8] = [0; 8];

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
                    CURRENT_AERIAL[entry_id] = 1; // Up Air
                } else if motion_kind == hash40("attack_air_lw") {
                    CURRENT_AERIAL[entry_id] = 2; // Down Air
                } else if motion_kind == hash40("attack_air_f") {
                    CURRENT_AERIAL[entry_id] = 3; // Forward Air
                } else if motion_kind == hash40("attack_air_b") {
                    CURRENT_AERIAL[entry_id] = 4; // Back Air
                } else if motion_kind == hash40("attack_air_n") {
                    CURRENT_AERIAL[entry_id] = 5; // Neutral Air
                }
            }
        } else {
            CURRENT_AERIAL[entry_id] = 0;
            AERIAL_TIMER[entry_id] = 0;
            AERIAL_TRIGGERED[entry_id] = false;
        }

        // --- 0. SCHWEBE-POSE-FIX ---
        if status_kind == *FIGHTER_STATUS_KIND_GUARD
            || status_kind == *FIGHTER_STATUS_KIND_GUARD_ON
            || status_kind == *FIGHTER_STATUS_KIND_JUMP
            || status_kind == *FIGHTER_STATUS_KIND_JUMP_AERIAL
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3
            || status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3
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
            || AIR_TETHER_PHASE[entry_id] > 0
        {
            let target_motion = if is_air { Hash40::new("fall") } else { Hash40::new("wait_1") };
            if MotionModule::motion_kind(fighter.module_accessor) != target_motion.hash {
                MotionModule::change_motion(fighter.module_accessor, target_motion, 0.0, 1.0, false, 0.0, false, false);
            }
        }

        // --- ALLE 5 LUFTANGRIFFE (Uair, Dair, Fair, Bair, Nair) ---
        if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR && CURRENT_AERIAL[entry_id] != 0 {
            AERIAL_TIMER[entry_id] += 1;
            if AERIAL_TIMER[entry_id] == 1 {
                AttackModule::clear_all(fighter.module_accessor);
            }
            if AERIAL_TIMER[entry_id] == 6 && !AERIAL_TRIGGERED[entry_id] {
                AERIAL_TRIGGERED[entry_id] = true;
                let lr = PostureModule::lr(fighter.module_accessor);
                let pos = PostureModule::pos(fighter.module_accessor);
                if CURRENT_AERIAL[entry_id] == 1 {
                    // UP AIR: Weiter nach oben und breiter nach links & rechts
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 22, 0, 0, 0, 0, 2.3, 0, 0, 0, 0, 0, 0, true);
                    macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 9.5, 270, 58, 0, 28, 11.5, 0.0, 22.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                } else if CURRENT_AERIAL[entry_id] == 2 {
                    // DOWN AIR: Schlachtfeld-Meteor-Finisher (30s Cooldown)
                    if DAIR_COOLDOWN[entry_id] == 0 {
                        DAIR_COOLDOWN[entry_id] = 1800;
                        macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 4.2, 0, 0, 0, 0, 0, 0, true);
                        macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 3.5, 0, 0, 0, 0, 0, 0, true);
                        macros::PLAY_SE(fighter, Hash40::new("se_common_bomb_m"));
                        macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 5.0, 270, 46, 0, 22, 130.0, 0.0, 6.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                    } else {
                        macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
                    }
                } else if CURRENT_AERIAL[entry_id] == 3 {
                    // FORWARD AIR: Zufällige Schleuderrichtung
                    let random_angle = RNG_TICK[entry_id];
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 12, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
                    macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 8.5, random_angle, 85, 0, 38, 6.5, 0.0, 6.0, 12.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                } else if CURRENT_AERIAL[entry_id] == 4 {
                    // BACK AIR: Dreht um + schießt kleinen Laser
                    PostureModule::reverse_lr(fighter.module_accessor);
                    PostureModule::update_rot_y_lr(fighter.module_accessor);
                    let new_lr = -lr;
                    MINI_LASER_ACTIVE[entry_id] = true;
                    MINI_LASER_TIMER[entry_id] = 35;
                    MINI_LASER_X[entry_id] = (*pos).x + (new_lr * 8.0);
                    MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
                    MINI_LASER_VX[entry_id] = new_lr * 3.8;
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
} else if CURRENT_AERIAL[entry_id] == 5 {
// NEUTRAL AIR: Energiestoß rundherum -> versetzt getroffene Gegner für 1,5 Sek. (90 Frames) in Witch Time!
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 6.0, 361, 30, 0, 20, 13.0, 0.0, 6.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
// Prüft bei Neutral Air auf Gegnertreffer -> aktiviert 1,5 Sekunden (90 Frames) Witch Time!
if CURRENT_AERIAL[entry_id] == 5 && AERIAL_TIMER[entry_id] >= 6 && AERIAL_TIMER[entry_id] <= 12 {
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 90 {
WITCH_TIME_TIMER[entry_id] = 90;
}
}
}
if AERIAL_TIMER[entry_id] >= 12 {
AttackModule::clear(fighter.module_accessor, 1, false);
}
if AERIAL_TIMER[entry_id] >= 20 {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
}
// --- NEUE BODEN-A-ATTACKEN: DASH ATTACK, DOWN TILT, FORWARD TILT, UP TILT ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH {
// DASH ATTACK: Vorwärts-Teleport-Sprint mit Schaden auf der Teleport-Bahn!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 1 {
AttackModule::clear_all(fighter.module_accessor);
}
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
let dash_dist = 26.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 13, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
PostureModule::set_pos(fighter.module_accessor, &Vector3f { x: (*pos).x + (lr * dash_dist), y: (*pos).y, z: (*pos).z });
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
// Zieht eine Hitbox über die gesamte Teleport-Bahn hinter sich her!
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 10.0, 50, 82, 0, 38, 6.0, 0.0, 6.0, 0.0, Some(0.0), Some(6.0), Some(-dash_dist), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] >= 10 {
AttackModule::clear(fighter.module_accessor, 12, false);
}
if GROUND_A_TIMER[entry_id] >= 18 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 {
// DOWN TILT: Setzt eine dunkle Giftwolke für 5 Sekunden (300 Frames) aus!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 1 {
AttackModule::clear_all(fighter.module_accessor);
}
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
POISON_TIMER[entry_id] = 300; // 5 Sekunden Giftwolke!
POISON_X[entry_id] = (*pos).x + (lr * 12.0);
POISON_Y[entry_id] = (*pos).y + 6.0;
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 6, 12, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3 {
// FORWARD TILT: Kleines, weit fliegendes Laser-Geschoss nach vorne!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 1 {
AttackModule::clear_all(fighter.module_accessor);
}
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
let lr = PostureModule::lr(fighter.module_accessor);
let pos = PostureModule::pos(fighter.module_accessor);
MINI_LASER_ACTIVE[entry_id] = true;
MINI_LASER_TIMER[entry_id] = 45; // Fliegt weit nach vorne!
MINI_LASER_X[entry_id] = (*pos).x + (lr * 8.0);
MINI_LASER_Y[entry_id] = (*pos).y + 6.0;
MINI_LASER_VX[entry_id] = lr * 3.5;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3 {
// UP TILT: Zwei dunkle Stacheln schießen links & rechts um ihn herum aus dem Boden!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 1 {
AttackModule::clear_all(fighter.module_accessor);
}
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
// Visuelle Stachel-Säulen (unten, mitte, spitze oben) auf beiden Seiten
for h in 1..4 {
let y_pos = (h as f32) * 5.0;
let scale = 1.3 - (h as f32 * 0.25);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, y_pos, 11, 0, 0, 0, scale, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, y_pos, -11, 0, 0, 0, scale, 0, 0, 0, 0, 0, 0, true);
}
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 8.5, 85, 78, 0, 35, 4.5, 0.0, 2.0, 11.0, Some(0.0), Some(16.0), Some(11.0), 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 13, 0, Hash40::new("top"), 8.5, 85, 78, 0, 35, 4.5, 0.0, 2.0, -11.0, Some(0.0), Some(16.0), Some(-11.0), 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] >= 12 {
AttackModule::clear(fighter.module_accessor, 12, false);
AttackModule::clear(fighter.module_accessor, 13, false);
}
if GROUND_A_TIMER[entry_id] >= 18 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
GROUND_A_TRIGGERED[entry_id] = false;
GROUND_A_TIMER[entry_id] = 0;
}
// --- AKTIVE DOWN-TILT GIFTWOLKE (5 Sekunden Schaden über Zeit an fester Position!) ---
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
macros::ATTACK(fighter, 14, 0, Hash40::new("top"), 1.5, 361, 0, 0, 0, 8.5, 0.0, rel_y, local_z, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if POISON_TIMER[entry_id] % 12 == 3 {
AttackModule::clear(fighter.module_accessor, 14, false);
}
if POISON_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 14, false);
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
// --- AKTIVER KLEINER LASER (Forward Smash kurz, Forward Tilt & Back Air) ---
if MINI_LASER_ACTIVE[entry_id] && MINI_LASER_TIMER[entry_id] > 0 {
MINI_LASER_TIMER[entry_id] -= 1;
MINI_LASER_X[entry_id] += MINI_LASER_VX[entry_id];
let my_pos = PostureModule::pos(fighter.module_accessor);
let rel_x = MINI_LASER_X[entry_id] - (*my_pos).x;
let rel_y = MINI_LASER_Y[entry_id] - (*my_pos).y;
let lr = PostureModule::lr(fighter.module_accessor);
let local_z = rel_x * lr;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, local_z, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 8.5, 361, 78, 0, 30, 4.0, 0.0, rel_y, local_z, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if MINI_LASER_TIMER[entry_id] == 0 {
MINI_LASER_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- AKTIVER 3-SEKUNDEN-DAUERSTRAHL ---
if LASER_BEAM_TIMER[entry_id] > 0 {
LASER_BEAM_TIMER[entry_id] -= 1;
if LASER_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..6 {
let z_pos = (step as f32) * 9.5;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0, z_pos, 0.0, 0.0, 0.0, 1.35, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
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
// --- 2. NEUTRAL B ---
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
// --- 3. SIDE B ---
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
// --- AKTIVES SIDE-B PROJEKTIL ---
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
// --- 4. UP B (360° Richtungs-Teleport in jede Stick-Richtung!) ---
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
// --- 5. DOWN B (Boden: Orbit-Pfeil | Luft: 2 sinkende Orbs + Licht-Schnur-Rotation im Schweben!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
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
if is_air {
AIR_TETHER_PHASE[entry_id] = 1;
AIR_TETHER_TIMER[entry_id] = total_frames;
AIR_TETHER_DROP_Y[entry_id] = 0.0;
AIR_TETHER_ANGLE[entry_id] = 0.0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else {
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
// --- AKTIVES LUFT-DOWN-B (2 Orbs sinken -> Schnur-Rotation um schwebenden Dark Star!) ---
if AIR_TETHER_PHASE[entry_id] > 0 {
KineticModule::clear_speed_all(fighter.module_accessor);
if AIR_TETHER_PHASE[entry_id] == 1 {
AIR_TETHER_DROP_Y[entry_id] -= 1.1;
let drop_y = AIR_TETHER_DROP_Y[entry_id];
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, drop_y, 12.0, 0.0, 0.0, 0.0, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, drop_y, -12.0, 0.0, 0.0, 0.0, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
if drop_y <= -28.0 {
AIR_TETHER_PHASE[entry_id] = 2;
}
} else if AIR_TETHER_PHASE[entry_id] == 2 {
AIR_TETHER_TIMER[entry_id] -= 1;
AIR_TETHER_ANGLE[entry_id] += 0.
12;
let z1 = AIR_TETHER_ANGLE[entry_id].cos() * 16.0;
let z2 = -z1;
let bottom_y = -28.0;
if AIR_TETHER_TIMER[entry_id] % 2 == 0 {
for s in 1..5 {
let frac = (s as f32) / 4.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0 + (bottom_y - 6.0) * frac, z1 * frac, 0.0, 0.0, 0.0, 0.55 + (frac * 0.4), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 6.0 + (bottom_y - 6.0) * frac, z2 * frac, 0.0, 0.0, 0.0, 0.55 + (frac * 0.4), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if AIR_TETHER_TIMER[entry_id] % 6 == 0 {
macros::ATTACK(fighter, 10, 0, Hash40::new("top"), 3.5, 361, 35, 0, 20, 4.0, 0.0, 6.0, 0.0, Some(0.0), Some(bottom_y), Some(z1), 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 11, 0, Hash40::new("top"), 3.5, 361, 35, 0, 20, 4.0, 0.0, 6.0, 0.0, Some(0.0), Some(bottom_y), Some(z2), 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if AIR_TETHER_TIMER[entry_id] % 6 == 3 {
AttackModule::clear(fighter.module_accessor, 10, false);
AttackModule::clear(fighter.module_accessor, 11, false);
}
if AIR_TETHER_TIMER[entry_id] <= 0 {
AIR_TETHER_PHASE[entry_id] = 0;
AttackModule::clear(fighter.module_accessor, 10, false);
AttackModule::clear(fighter.module_accessor, 11, false);
}
}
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
// --- 6. FINAL SMASH (Witch Time NUR auf alle Gegner, Dark Star bleibt schnell!) ---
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
if FINAL_TIMER[entry_id] >= 15 {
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
// --- AKTIVE WITCH TIME (Für Final Smash 10s UND Neutral Air 1,5s!) ---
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
