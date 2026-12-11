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

static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];
static mut DAIR_COOLDOWN: [i32; 8] = [0; 8];
static mut CURSE_DOT_TIMER: [i32; 8] = [0; 8];

// Neutral B: Nach vorne wachsende Multi-Hit-Schockwelle (~20% voll aufgeladen)
static mut NB_CHARGING: [bool; 8] = [false; 8];
static mut NB_CHARGE: [i32; 8] = [0; 8];
static mut NB_WAVE_TIMER: [i32; 8] = [0; 8];
static mut NB_WAVE_X: [f32; 8] = [0.0; 8];
static mut NB_WAVE_Y: [f32; 8] = [0.0; 8];
static mut NB_WAVE_DIR: [f32; 8] = [1.0; 8];
static mut NB_WAVE_POWER: [f32; 8] = [0.0; 8];

// Side B (Boden & Luft): Aufladbarer Stachel-Pfeil (9% unaufgeladen -> 18% voll aufgeladen, größere Hitbox)
static mut SB_CHARGE: [i32; 8] = [0; 8];
static mut ARROW_ACTIVE: [bool; 8] = [false; 8];
static mut ARROW_TIMER: [i32; 8] = [0; 8];
static mut ARROW_X: [f32; 8] = [0.0; 8];
static mut ARROW_Y: [f32; 8] = [0.0; 8];
static mut ARROW_VX: [f32; 8] = [0.0; 8];
static mut ARROW_POWER: [f32; 8] = [0.0; 8];

// Down B Boden (Pfeil-Salve) & Luft (0,5s Vorbereitung -> 3-Sekunden-Laser)
static mut DB_ARROW_ACTIVE: [bool; 8] = [false; 8];
static mut DB_ARROW_TIMER: [i32; 8] = [0; 8];
static mut DB_ARROW_X: [f32; 8] = [0.0; 8];
static mut DB_ARROW_Y: [f32; 8] = [0.0; 8];
static mut DB_ARROW_VX: [f32; 8] = [0.0; 8];
static mut AIR_DB_WINDUP: [i32; 8] = [0; 8];
static mut LASER_BEAM_TIMER: [i32; 8] = [0; 8];
static mut LASER_BEAM_X: [f32; 8] = [0.0; 8];
static mut LASER_BEAM_Y: [f32; 8] = [0.0; 8];
static mut LASER_BEAM_DIR: [f32; 8] = [1.0; 8];

// Smash Attacks (D-Smash: 8%->18%, U-Smash: 8%->16% + Rauchwolke, F-Smash: 9% Laser)
static mut SMASH_CHARGE_FRAMES: [i32; 8] = [0; 8];
static mut SMASH_TIMER: [i32; 8] = [0; 8];
static mut SMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut FSMASH_BEAM_TIMER: [i32; 8] = [0; 8];
static mut USMASH_SMOKE_TIMER: [i32; 8] = [0; 8];
static mut USMASH_SMOKE_X: [f32; 8] = [0.0; 8];
static mut USMASH_SMOKE_Y: [f32; 8] = [0.0; 8];

// Tilts, Jab & Giftwolke
static mut GROUND_A_TIMER: [i32; 8] = [0; 8];
static mut GROUND_A_TRIGGERED: [bool; 8] = [false; 8];
static mut POISON_CLOUD_TIMER: [i32; 8] = [0; 8];
static mut POISON_CLOUD_X: [f32; 8] = [0.0; 8];
static mut POISON_CLOUD_Y: [f32; 8] = [0.0; 8];

// Aerials & DaIR Stage-Explosion (10%)
static mut CURRENT_AERIAL: [i32; 8] = [0; 8];
static mut AERIAL_TIMER: [i32; 8] = [0; 8];
static mut AERIAL_TRIGGERED: [bool; 8] = [false; 8];
static mut DAIR_EXPLOSION_TIMER: [i32; 8] = [0; 8];

// Telekinese-Würfe
static mut THROW_TIMER: [i32; 8] = [0; 8];
static mut THROW_TRIGGERED: [bool; 8] = [false; 8];
static mut DK_CARRY_ACTIVE: [bool; 8] = [false; 8];
static mut DK_CARRY_TIMER: [i32; 8] = [0; 8];
static mut DK_CARRY_TARGET: [u32; 8] = [999; 8];
static mut UTHROW_LASER_TIMER: [i32; 8] = [0; 8];

// Final Smash
static mut FS_BEAM_TIMER: [i32; 8] = [0; 8];

unsafe extern "C" fn dark_star_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }
        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_b = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
        let my_pos = PostureModule::pos(fighter.module_accessor);
        let lr = PostureModule::lr(fighter.module_accessor);

        if SPECIAL_COOLDOWN[entry_id] > 0 { SPECIAL_COOLDOWN[entry_id] -= 1; }
        if DAIR_COOLDOWN[entry_id] > 0 { DAIR_COOLDOWN[entry_id] -= 1; }

        // --- 1. NEUTRAL B (Stehen bleiben + nach vorne wachsende Multi-Hit-Schockwelle bis ~20%) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N {
            KineticModule::clear_speed_all(fighter.module_accessor);
            if is_holding_b && NB_CHARGE[entry_id] < 70 {
                NB_CHARGING[entry_id] = true;
                NB_CHARGE[entry_id] += 1;
                if NB_CHARGE[entry_id] % 5 == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 6, 0, 0, 0, 0.8 + (NB_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
                }
            } else if SPECIAL_COOLDOWN[entry_id] == 0 {
                SPECIAL_COOLDOWN[entry_id] = 28;
                NB_WAVE_POWER[entry_id] = (NB_CHARGE[entry_id] as f32) / 70.0;
                NB_CHARGING[entry_id] = false;
                NB_CHARGE[entry_id] = 0;
                NB_WAVE_TIMER[entry_id] = 18;
                NB_WAVE_X[entry_id] = (*my_pos).x + (lr * 8.0);
                NB_WAVE_Y[entry_id] = (*my_pos).y + 8.0;
                NB_WAVE_DIR[entry_id] = lr;
                let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
                StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
            }
        } else {
            NB_CHARGING[entry_id] = false;
            NB_CHARGE[entry_id] = 0;
        }

        if NB_WAVE_TIMER[entry_id] > 0 {
            NB_WAVE_TIMER[entry_id] -= 1;
            KineticModule::clear_speed_all(fighter.module_accessor);
            let progress = (18 - NB_WAVE_TIMER[entry_id]) as f32 / 18.0;
            NB_WAVE_X[entry_id] += NB_WAVE_DIR[entry_id] * 1.9;
            let rel_z = (NB_WAVE_X[entry_id] - (*my_pos).x) * lr;
            let rel_y = NB_WAVE_Y[entry_id] - (*my_pos).y;
            let p = NB_WAVE_POWER[entry_id];
            let scale = (0.9 + progress * 2.1) * (0.85 + p * 0.35);
            let radius = (4.5 + progress * 8.5) * (0.85 + p * 0.3);

            macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);

            if NB_WAVE_TIMER[entry_id] % 3 == 0 {
                let tick_dmg = 1.6 + (p * 1.8);
                let is_last = NB_WAVE_TIMER[entry_id] <= 3;
                let kbg = if is_last { 85 } else { 15 };
                let bkb = if is_last { 42 } else { 12 };
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), tick_dmg, 45, kbg, 0, bkb, radius, 0.0, rel_y, rel_z, None, None, None, 0.4, 0.6, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
            } else if NB_WAVE_TIMER[entry_id] % 3 == 1 {
                AttackModule::clear(fighter.module_accessor, 0, false);
            }
            if NB_WAVE_TIMER[entry_id] == 0 {
                AttackModule::clear(fighter.module_accessor, 0, false);
            }
        }

        // --- 2. SIDE B (Boden & Luft: Aufladbarer Stachel-Pfeil, größere Hitbox, 9% -> 18% Schaden) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S {
            KineticModule::clear_speed_all(fighter.module_accessor);
            if is_holding_b && SB_CHARGE[entry_id] < 65 {
                SB_CHARGE[entry_id] += 1;
                if SB_CHARGE[entry_id] % 5 == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 8, 0, 0, 0, 0.9 + (SB_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
                }
            } else if SPECIAL_COOLDOWN[entry_id] == 0 {
                SPECIAL_COOLDOWN[entry_id] = 26;
                ARROW_POWER[entry_id] = (SB_CHARGE[entry_id] as f32) / 65.0;
                SB_CHARGE[entry_id] = 0;
                ARROW_ACTIVE[entry_id] = true;
                ARROW_TIMER[entry_id] = 42;
                ARROW_X[entry_id] = (*my_pos).x + (lr * 10.0);
                ARROW_Y[entry_id] = (*my_pos).y + 8.0;
                ARROW_VX[entry_id] = lr * (3.1 + ARROW_POWER[entry_id] * 0.9);
                let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
                StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
            }
        } else {
            SB_CHARGE[entry_id] = 0;
        }

        if ARROW_ACTIVE[entry_id] {
            ARROW_TIMER[entry_id] -= 1;
            ARROW_X[entry_id] += ARROW_VX[entry_id];
            let rel_z = (ARROW_X[entry_id] - (*my_pos).x) * lr;
            let rel_y = ARROW_Y[entry_id] - (*my_pos).y;
            let p = ARROW_POWER[entry_id];
            let dmg = 9.0 + (p * 9.0); // 9% unaufgeladen -> 18% voll aufgeladen!
            let rad = 6.2 + (p * 2.2); // Etwas größere Hitbox!
            if ARROW_TIMER[entry_id] % 2 == 0 {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.3 + p * 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
            }
            macros::ATTACK(fighter, 1, 0, Hash40::new("top"), dmg, 361, 80 + (p * 12.0) as i32, 0, 32 + (p * 10.0) as i32, rad, 0.0, rel_y, rel_z, None, None, None, 0.95, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
            if ARROW_TIMER[entry_id] <= 0 || AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
                ARROW_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 1, false);
}
}
// --- 3. UP B (Teleport nach Stick-Richtung mit Schadens-Explosion) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 28;
let sx = ControlModule::get_stick_x(fighter.module_accessor);
let sy = ControlModule::get_stick_y(fighter.module_accessor);
let dx = if sx.abs() < 0.2 && sy.abs() < 0.2 { 0.0 } else { sx * 36.0 };
let dy = if sx.abs() < 0.2 && sy.abs() < 0.2 { 38.0 } else { sy * 36.0 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
PostureModule::set_pos(fighter.module_accessor, &Vector3f {
x: (*my_pos).x + dx,
y: (*my_pos).y + dy,
z: (*my_pos).z
});
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 9.5, 70, 82, 0, 38, 11.0, 0.0, 8.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
KineticModule::clear_speed_all(fighter.module_accessor);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else if SPECIAL_COOLDOWN[entry_id] == 20 {
AttackModule::clear(fighter.module_accessor, 2, false);
}
// --- 4. DOWN B (Boden: Pfeil-Salve | Luft: 0,5s Vorbereitung -> 3-Sekunden-Laser) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW && SPECIAL_COOLDOWN[entry_id] == 0 && AIR_DB_WINDUP[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 35;
if is_air {
// Startet zuerst die 0,5 Sekunden (30 Frames) Vorbereitungs-Pose in der Luft!
AIR_DB_WINDUP[entry_id] = 30;
KineticModule::clear_speed_all(fighter.module_accessor);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else {
DB_ARROW_ACTIVE[entry_id] = true;
DB_ARROW_TIMER[entry_id] = 45;
DB_ARROW_X[entry_id] = (*my_pos).x + (lr * 10.0);
DB_ARROW_Y[entry_id] = (*my_pos).y + 8.0;
DB_ARROW_VX[entry_id] = lr * 3.4;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
// 0,5-Sekunden-Vorbereitung für Luft-Down-B (stellt sich nach vorne aus, bevor es losgeht)
if AIR_DB_WINDUP[entry_id] > 0 {
AIR_DB_WINDUP[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if AIR_DB_WINDUP[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
}
if AIR_DB_WINDUP[entry_id] == 0 {
LASER_BEAM_TIMER[entry_id] = 180;
LASER_BEAM_X[entry_id] = (*my_pos).x;
LASER_BEAM_Y[entry_id] = (*my_pos).y + 8.0;
LASER_BEAM_DIR[entry_id] = lr;
}
}
if DB_ARROW_ACTIVE[entry_id] {
DB_ARROW_TIMER[entry_id] -= 1;
DB_ARROW_X[entry_id] += DB_ARROW_VX[entry_id];
let rel_z = (DB_ARROW_X[entry_id] - (*my_pos).x) * lr;
let rel_y = DB_ARROW_Y[entry_id] - (*my_pos).y;
if DB_ARROW_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 10.0, 45, 88, 0, 36, 5.5, 0.0, rel_y, rel_z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if DB_ARROW_TIMER[entry_id] <= 0 || AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
DB_ARROW_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 3, false);
}
}
if LASER_BEAM_TIMER[entry_id] > 0 {
LASER_BEAM_TIMER[entry_id] -= 1;
let start_z = (LASER_BEAM_X[entry_id] - (*my_pos).x) * lr;
let rel_y = LASER_BEAM_Y[entry_id] - (*my_pos).y;
let dir_sign = LASER_BEAM_DIR[entry_id] * lr;
let end_z = start_z + (dir_sign * 65.0);
if LASER_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..7 {
let bz = start_z + (dir_sign * (step as f32) * 10.0);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, bz, 0.0, 0.0, 0.0, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if LASER_BEAM_TIMER[entry_id] % 10 == 0 {
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 1.6, 361, 30, 0, 18, 4.5, 0.0, rel_y, start_z, Some(0.0), Some(rel_y), Some(end_z), 0.3, 0.4, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if LASER_BEAM_TIMER[entry_id] % 10 == 5 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
if LASER_BEAM_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
}
// --- 5. SMASH ATTACKS (D-Smash: 8%->18%, U-Smash: 8%->16% + Rauchwolke, F-Smash: 9% Laser) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD || status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD {
if SMASH_CHARGE_FRAMES[entry_id] < 60 {
SMASH_CHARGE_FRAMES[entry_id] += 1;
}
}
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 8 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
FSMASH_BEAM_TIMER[entry_id] = 16;
}
if SMASH_TIMER[entry_id] >= 25 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
// UP SMASH: 8% (unaufgeladen) bis 16% (voll aufgeladen) + hinterlässt Schadens-Rauchwolke!
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] == 8 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
let charge_ratio = (SMASH_CHARGE_FRAMES[entry_id] as f32) / 60.0;
let usmash_dmg = 8.0 + (charge_ratio * 8.0); // 8% -> 16%
SMASH_CHARGE_FRAMES[entry_id] = 0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 20, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), usmash_dmg, 88, 86, 0, 38, 11.0, 0.0, 18.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
// Rauchwolke über/vor dem Dark Star spawnen
USMASH_SMOKE_TIMER[entry_id] = 150; // 2,5 Sekunden aktiv
USMASH_SMOKE_X[entry_id] = (*my_pos).x;
USMASH_SMOKE_Y[entry_id] = (*my_pos).y + 18.0;
}
if SMASH_TIMER[entry_id] == 15 { AttackModule::clear(fighter.module_accessor, 4, false); }
if SMASH_TIMER[entry_id] >= 24 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4 {
// DOWN SMASH: 8% (unaufgeladen) bis 18% (voll aufgeladen)!
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] == 8 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
let charge_ratio = (SMASH_CHARGE_FRAMES[entry_id] as f32) / 60.0;
let dsmash_dmg = 8.0 + (charge_ratio * 10.0); // 8% -> 18%
SMASH_CHARGE_FRAMES[entry_id] = 0;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), dsmash_dmg, 45, 88, 0, 38, 13.5, 0.0, 8.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if SMASH_TIMER[entry_id] == 15 { AttackModule::clear(fighter.module_accessor, 4, false); }
if SMASH_TIMER[entry_id] >= 24 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
SMASH_TRIGGERED[entry_id] = false;
SMASH_TIMER[entry_id] = 0;
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD
&& status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4_START && status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD
{
SMASH_CHARGE_FRAMES[entry_id] = 0;
}
}
// Aktiver Forward-Smash-Strahl (9% Schaden, Dark Star bleibt stehen)
if FSMASH_BEAM_TIMER[entry_id] > 0 {
FSMASH_BEAM_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if FSMASH_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..6 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 8.0, (step as f32) * 8.0, 0.0, 0.0, 0.0, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 9.0, 361, 88, 0, 38, 5.2, 0.0, 8.0, 6.0, Some(0.0), Some(8.0), Some(42.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
if FSMASH_BEAM_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
}
// Aktive Up-Smash-Rauchwolke (macht Schaden beim Reinlaufen)
if USMASH_SMOKE_TIMER[entry_id] > 0 {
USMASH_SMOKE_TIMER[entry_id] -= 1;
let rel_z = (USMASH_SMOKE_X[entry_id] - (*my_pos).x) * lr;
let rel_y = USMASH_SMOKE_Y[entry_id] - (*my_pos).y;
if USMASH_SMOKE_TIMER[entry_id] % 4 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
if USMASH_SMOKE_TIMER[entry_id] % 12 == 0 {
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 1.8, 70, 20, 0, 15, 10.5, 0.0, rel_y, rel_z, None, None, None, 0.2, 0.3, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if USMASH_SMOKE_TIMER[entry_id] % 12 == 4 {
AttackModule::clear(fighter.module_accessor, 12, false);
}
if USMASH_SMOKE_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 12, false);
}
}
// --- 6. JAB (7%), TILTS (F-Tilt 8%) & DASH ATTACK ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK || status_kind == *FIGHTER_STATUS_KIND_ATTACK_100 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 4 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 4, 0, 0, 0, 1.35, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 7.0, 45, 55, 0, 32, 8.5, 0.0, 8.0, 3.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] == 9 { AttackModule::clear(fighter.module_accessor, 5, false); }
if GROUND_A_TIMER[entry_id] >= 14 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 8.0, 361, 80, 0, 32, 7.5, 0.0, 8.0, 10.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] == 11 { AttackModule::clear(fighter.module_accessor, 5, false); }
if GROUND_A_TIMER[entry_id] >= 17 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 16, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 9.0, 88, 82, 0, 34, 8.5, 0.0, 15.0, 0.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] == 11 { AttackModule::clear(fighter.module_accessor, 5, false); }
if GROUND_A_TIMER[entry_id] >= 17 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 5 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
POISON_CLOUD_TIMER[entry_id] = 150;
POISON_CLOUD_X[entry_id] = (*my_pos).x + (lr * 12.0);
POISON_CLOUD_Y[entry_id] = (*my_pos).y + 6.0;
}
if GROUND_A_TIMER[entry_id] >= 16 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH {
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] >= 4 && GROUND_A_TIMER[entry_id] <= 11 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: lr * 2.4, y: 0.0, z: 0.0 });
if !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 6, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 9.5, 50, 80, 0, 35, 8.0, 0.0, 8.0, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if GROUND_A_TIMER[entry_id] == 12 { AttackModule::clear(fighter.module_accessor, 5, false); }
if GROUND_A_TIMER[entry_id] >= 19 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
GROUND_A_TRIGGERED[entry_id] = false;
GROUND_A_TIMER[entry_id] = 0;
}
if POISON_CLOUD_TIMER[entry_id] > 0 {
POISON_CLOUD_TIMER[entry_id] -= 1;
let rel_z = (POISON_CLOUD_X[entry_id] - (*my_pos).x) * lr;
let rel_y = POISON_CLOUD_Y[entry_id] - (*my_pos).y;
if POISON_CLOUD_TIMER[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
if POISON_CLOUD_TIMER[entry_id] % 15 == 0 {
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), 1.5, 361, 10, 0, 10, 9.0, 0.0, rel_y, rel_z, None, None, None, 0.1, 0.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if POISON_CLOUD_TIMER[entry_id] % 15 == 5 {
AttackModule::clear(fighter.module_accessor, 6, false);
}
if POISON_CLOUD_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 6, false);
}
}
// --- 7. ALLE 5 LUFTANGRIFFE ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR {
if CURRENT_AERIAL[entry_id] == 0 {
if motion_kind == hash40("attack_air_hi") { CURRENT_AERIAL[entry_id] = 1; }
else if motion_kind == hash40("attack_air_lw") { CURRENT_AERIAL[entry_id] = 2; }
else if motion_kind == hash40("attack_air_f") { CURRENT_AERIAL[entry_id] = 3; }
else if motion_kind == hash40("attack_air_b") { CURRENT_AERIAL[entry_id] = 4; }
else if motion_kind == hash40("attack_air_n") { CURRENT_AERIAL[entry_id] = 5; }
}
AERIAL_TIMER[entry_id] += 1;
if AERIAL_TIMER[entry_id] == 5 && !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
if CURRENT_AERIAL[entry_id] == 1 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 16, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), 9.5, 80, 82, 0, 34, 8.5, 0.0, 15.0, 0.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if CURRENT_AERIAL[entry_id] == 2 && DAIR_COOLDOWN[entry_id] == 0 {
DAIR_COOLDOWN[entry_id] = 150;
DAIR_EXPLOSION_TIMER[entry_id] = 12;
for gx in -4..=4 {
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), (gx as f32) * 18.0, 4.0, 0.0, 0.0, 0.0, 0.0, 1.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), 10.0, 270, 75, 0, 35, 16.0, 0.0, 4.0, -75.0, Some(0.0), Some(4.0), Some(75.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if CURRENT_AERIAL[entry_id] == 3 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), 9.0, 361, 80, 0, 32, 7.5, 0.0, 8.0, 10.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if CURRENT_AERIAL[entry_id] == 4 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, -10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), 10.0, 361, 82, 0, 34, 7.5, 0.0, 8.0, -10.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
} else if CURRENT_AERIAL[entry_id] == 5 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), 8.5, 361, 78, 0, 30, 10.0, 0.0, 8.0, 0.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if AERIAL_TIMER[entry_id] == 12 { AttackModule::clear(fighter.module_accessor, 7, false); }
if AERIAL_TIMER[entry_id] >= 18 {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
AERIAL_TRIGGERED[entry_id] = false;
}
if DAIR_EXPLOSION_TIMER[entry_id] > 0 {
DAIR_EXPLOSION_TIMER[entry_id] -= 1;
if DAIR_EXPLOSION_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- 8. ALLE 4 TELEKINESE-WÜRFE ---
if status_kind == *FIGHTER_STATUS_KIND_THROW {
THROW_TIMER[entry_id] += 1;
if THROW_TIMER[entry_id] == 3 && !THROW_TRIGGERED[entry_id] {
THROW_TRIGGERED[entry_id] = true;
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
x: (*my_pos).x - (lr * 11.0),
y: (*my_pos).y + 4.0,
z: (*my_pos).z
});
break;
}
}
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, -11, 0, 0, 0, 1.9, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 11.0, 45, 92, 0, 42, 10.0, 0.0, 8.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if motion_kind == hash40("throw_lw") {
CURSE_DOT_TIMER[entry_id] = 180;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 4, 8, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 4.0, 75, 45, 0, 28, 8.5, 0.0, 4.0, 8.0, None, None, None, 0.7, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if THROW_TIMER[entry_id] == 10 { AttackModule::clear(fighter.module_accessor, 9, false); }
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
let t_boma = sv_battle_object::module_accessor(DK_CARRY_TARGET[entry_id]);
if !t_boma.is_null() {
KineticModule::clear_speed_all(t_boma);
PostureModule::set_pos(t_boma, &Vector3f {
x: (*my_pos).x + (lr * 7.0),
y: (*my_pos).y + 11.0,
z: (*my_pos).z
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
// --- 9. FINAL SMASH ---
if status_kind == *FIGHTER_STATUS_KIND_FINAL && FS_BEAM_TIMER[entry_id] == 0 {
FS_BEAM_TIMER[entry_id] = 90;
WITCH_TIME_TIMER[entry_id] = 150;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
if FS_BEAM_TIMER[entry_id] > 0 {
FS_BEAM_TIMER[entry_id] -= 1;
KineticModule::clear_speed_all(fighter.module_accessor);
if FS_BEAM_TIMER[entry_id] % 2 == 0 {
for step in 1..9 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, 10.0, (step as f32) * 11.0, 0.0, 0.0, 0.0, 2.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if FS_BEAM_TIMER[entry_id] % 6 == 0 {
let is_end = FS_BEAM_TIMER[entry_id] <= 6;
let kbg = if is_end { 115 } else { 15 };
let bkb = if is_end { 55 } else { 12 };
macros::ATTACK(fighter, 11, 0, Hash40::new("top"), 2.4, 42, kbg, 0, bkb, 11.0, 0.0, 10.0, 8.0, Some(0.0), Some(10.0), Some(88.0), 0.3, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
} else if FS_BEAM_TIMER[entry_id] % 6 == 3 {
AttackModule::clear(fighter.module_accessor, 11, false);
}
if FS_BEAM_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 11, false);
}
}
// --- 10. AKTIVE WITCH TIME ---
if WITCH_TIME_TIMER[entry_id] > 0 {
WITCH_TIME_TIMER[entry_id] -= 1;
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let target_boma = sv_battle_object::module_accessor(obj_id);
if !target_boma.is_null() && obj_id != my_id {
SlowModule::set(target_boma, 3, 2, 0, false, 0);
}
}
}
}
}
pub fn install() {
Agent::new("purin")
.on_line(Main, dark_star_frame)
.install();
}
