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

// Speichert die Down-Smash-Aufladungen (0 bis 3) für Side-B
static mut DARK_ARROW_STACKS: [i32; 8] = [0; 8];
// Speichert die verbleibende Zeit (in Frames) für den rotierenden Down-B-Pfeil
static mut ORBIT_ARROW_TIMER: [i32; 8] = [0; 8];
static mut ORBIT_ANGLE: [f32; 8] = [0.0; 8];

// UP SMASH: Dark Explosion + nachwirkende Schattenwolke
unsafe extern "C" fn purin_attackhi4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 88, 95, 0, 45, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
    for _ in 0..4 {
        if macros::is_excute(agent) {
            macros::EFFECT(agent, Hash40::new("sys_damage_purple"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.6, 4, 4, 4, 0, 0, 0, true);
            macros::ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 90, 20, 0, 15, 8.5, 0.0, 14.0, 0.0, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
        }
        wait(agent.lua_state_agent, 5.0);
        if macros::is_excute(agent) {
            AttackModule::clear_all(agent.module_accessor);
        }
    }
}

// DOWN SMASH: Zwei dunkle Energie-Orbs links & rechts + lädt Side-B Stack auf
unsafe extern "C" fn purin_attacklw4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 12.0);
    if macros::is_excute(agent) {
        let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id < 8 && DARK_ARROW_STACKS[entry_id] < 3 {
            DARK_ARROW_STACKS[entry_id] += 1;
        }
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, 11, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, -11, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_bomb_m"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 13.0, 35, 90, 0, 40, 7.5, 0.0, 6.0, 11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 13.0, 145, 90, 0, 40, 7.5, 0.0, 6.0, -11.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// NEUTRAL B (Boden): Riesige dunkle Schockwelle um den Dark Star
unsafe extern "C" fn purin_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 45, 98, 0, 50, 16.0, 0.0, 7.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// NEUTRAL B (Luft): Horizontale dunkle Sternen-Salve nach links & rechts
unsafe extern "C" fn purin_specialairn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, 14, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, -14, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_l"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 361, 85, 0, 35, 6.5, 0.0, 6.0, 14.0, Some(0.0), Some(6.0), Some(24.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 12.0, 361, 85, 0, 35, 6.5, 0.0, 6.0, -14.0, Some(0.0), Some(6.0), Some(-24.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// SIDE B: Dark Arrows (skaliert mit den Down-Smash-Aufladungen!)
unsafe extern "C" fn purin_specials(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        let stacks = if entry_id < 8 { DARK_ARROW_STACKS[entry_id] } else { 0 };
        let damage = 10.0 + (stacks as f32 * 4.0);
        let reach = 18.0 + (stacks as f32 * 8.0);
        if entry_id < 8 {
            DARK_ARROW_STACKS[entry_id] = 0; // Aufladungen verbrauchen
        }
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, reach * 0.5, 0, 0, 0, 1.2 + (stacks as f32 * 0.3), 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_l"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), damage, 40, 92, 0, 40, 5.5 + (stacks as f32), 0.0, 6.0, 6.0, Some(0.0), Some(6.0), Some(reach), 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// UP B: Dark Teleport nach oben + lila Energie-Explosion
unsafe extern "C" fn purin_specialhi(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_warp"));
        VisibilityModule::set_whole(agent.module_accessor, false);
        KineticModule::add_speed(agent.module_accessor, &Vector3f { x: 0.0, y: 3.8, z: 0.0 });
    }
    wait(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        VisibilityModule::set_whole(agent.module_accessor, true);
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 11.0, 75, 85, 0, 45, 9.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// DOWN B: Aktiviert den rotierenden Schatten-Pfeil (3 bis 7 Sekunden je nach Aufladung)
unsafe extern "C" fn purin_speciallw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
let entry_id = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
if entry_id < 8 {
// Standardmäßig 4 Sekunden (240 Frames), bei gehaltenem B bis zu 7 Sekunden (420 Frames)
let is_holding = ControlModule::check_button_on(agent.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
ORBIT_ARROW_TIMER[entry_id] = if is_holding { 420 } else { 210 };
}
macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_m"));
}
}
// Frame-Loop: Steuert den rotierenden Down-B-Pfeil & die Stack-Aura
unsafe extern "C" fn purin_frame(fighter: &mut L2CFighterCommon) {
unsafe {
let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
if entry_id >= 8 {
return;
}
// Rotierender Orbit-Pfeil für Down-B
if ORBIT_ARROW_TIMER[entry_id] > 0 {
ORBIT_ARROW_TIMER[entry_id] -= 1;
ORBIT_ANGLE[entry_id] += 0.14;
let radius = 13.0;
let offset_z = ORBIT_ANGLE[entry_id].cos() * radius;
let offset_y = 6.0 + ORBIT_ANGLE[entry_id].sin() * 3.0;
if ORBIT_ARROW_TIMER[entry_id] % 3 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_damage_purple"), Hash40::new("top"), 0.0, offset_y, offset_z, 0.0, 0.0, 0.0, 1.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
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
.game_acmd("game_attackhi4", purin_attackhi4, Default)
.game_acmd("game_attacklw4", purin_attacklw4, Default)
.game_acmd("game_specialn", purin_specialn, Default)
.game_acmd("game_specialairn", purin_specialairn, Default)
.game_acmd("game_specials", purin_specials, Default)
.game_acmd("game_specialairs", purin_specials, Default)
.game_acmd("game_specialhi", purin_specialhi, Default)
.game_acmd("game_specialairhi", purin_specialhi, Default)
.game_acmd("game_speciallw", purin_speciallw, Default)
.game_acmd("game_specialairlw", purin_speciallw, Default)
.on_line(Main, purin_frame)
.install();
}
