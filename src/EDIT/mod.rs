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
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];

// ==================== 1. UP SMASH (Dunkler Ausbruch + lila Schattenwolke, ohne Einfrieren!) ====================
unsafe extern "C" fn game_attackhi4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 88, 95, 0, 45, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        // Schattenwolke direkt im Anschluss, beendet sich sauber bei Frame 19!
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 5.0, 90, 30, 0, 20, 9.0, 0.0, 14.0, 0.0, None, None, None, 0.5, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 19.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn effect_attackhi4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 15, 0, 0, 0, 0, 1.5, 3, 3, 3, 0, 0, 0, true);
    }
}

// ==================== 2. DOWN SMASH (Zwei lila Schatten-Orbs links & rechts, ohne Einfrieren!) ====================
unsafe extern "C" fn game_attacklw4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id < 8 && DARK_ARROW_STACKS[entry_id] < 3 {
            DARK_ARROW_STACKS[entry_id] += 1;
        }
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 13.0, 35, 90, 0, 40, 7.5, 0.0, 6.0, 11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 13.0, 145, 90, 0, 40, 7.5, 0.0, 6.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn effect_attacklw4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
    }
}

// ==================== 3. SIDE B (Dark Arrows: Lila Energie-Strahl statt Explosion!) ====================
unsafe extern "C" fn game_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        let stacks = if entry_id < 8 { DARK_ARROW_STACKS[entry_id] } else { 0 };
        let damage = 10.0 + (stacks as f32 * 4.0);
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
        // Drei gestaffelte lila Energie-Spitzen bilden einen echten Dark Arrow nach vorne!
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 18, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 26, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
    }
}

// ==================== 4. FRAME-LOOP: Übernimmt Neutral B, Up B, Down B & den rotierenden Pfeil direkt! ====================
unsafe extern "C" fn purin_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }

        if SPECIAL_COOLDOWN[entry_id] > 0 {
            SPECIAL_COOLDOWN[entry_id] -= 1;
        }

        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;

        // --- NEUTRAL B (Fängt Walzer sofort ab -> Schockwelle am Boden / Sternen-Salve in der Luft) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N && SPECIAL_COOLDOWN[entry_id] == 0 {
            SPECIAL_COOLDOWN[entry_id] = 25;
            if is_air {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 14, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, -14, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 12.0, 361, 85, 0, 35, 6.5, 0.0, 6.0, 14.0, Some(0.0), Some(6.0), Some(24.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 12.0, 361, 85, 0, 35, 6.5, 0.0, 6.0, -14.0, Some(0.0), Some(6.0), Some(-24.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
            } else {
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 2.8, 0, 0, 0, 0, 0, 0, true);
                macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 18.0, 45, 98, 0, 50, 16.0, 0.0, 7.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
                StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
            }
        }

        // --- UP B (Fängt Gesang sofort ab -> Dark Teleport nach oben!) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 {
            SPECIAL_COOLDOWN[entry_id] = 30;
            macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
            let pos = PostureModule::pos(fighter.module_accessor);
            PostureModule::set_pos(fighter.module_accessor, &Vector3f { x: (*pos).x, y: (*pos).y + 28.0, z: (*pos).z });
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 11.0, 75, 85, 0, 45, 9.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL_SPECIAL, true);
}
// --- DOWN B (Fängt Erholung sofort ab -> Aktiviert den rotierenden Schatten-Pfeil für 3 bis 7 Sek!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW && SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
let is_holding = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
ORBIT_ARROW_TIMER[entry_id] = if is_holding { 420 } else { 210 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
if is_air {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
} else {
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
// Hitboxen der B-Moves nach 5 Frames sauber wieder löschen
if SPECIAL_COOLDOWN[entry_id] == 18 || SPECIAL_COOLDOWN[entry_id] == 23 {
AttackModule::clear_all(fighter.module_accessor);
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
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 3.0, 361, 30, 0, 20, 4.5, 0.0, offset_y, offset_z, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
} else if ORBIT_ARROW_TIMER[entry_id] % 8 == 3 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
}
}
}
pub fn install() {
Agent::new("purin")
.game_acmd("game_attackhi4", game_attackhi4, Default)
.effect_acmd("effect_attackhi4", effect_attackhi4, Default)
.game_acmd("game_attacklw4", game_attacklw4, Default)
.effect_acmd("effect_attacklw4", effect_attacklw4, Default)
.game_acmd("game_specials", game_specials, Default)
.effect_acmd("effect_specials", effect_specials, Default)
.game_acmd("game_specialairs", game_specials, Default)
.effect_acmd("effect_specialairs", effect_specials, Default)
.on_line(Main, purin_frame)
.install();
}
