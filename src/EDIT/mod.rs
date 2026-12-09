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

// Speichert die Aufladungen durch Down-Smash (0 bis 3) für Side-B
static mut DARK_ARROW_STACKS: [i32; 8] = [0; 8];

// UP SMASH: Dark Explosion + Schattenwolke über dem Dark Star
unsafe extern "C" fn purin_attackhi4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        // Dunkle Haupt-Explosion über dem Dark Star
        macros::EFFECT(agent, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT(agent, Hash40::new("sys_purple_hit"), Hash40::new("top"), 0, 14, 0, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        macros::PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 88, 95, 0, 45, 9.5, 0.0, 14.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
    }
    wait(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
    // Nachwirkende dunkle Schattenwolke (Multi-Hit Schaden)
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
        // Dunkle Orbs vorne und hinten explodieren gleichzeitig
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

// Zeigt lila Aura, solange Dark-Arrow-Stacks geladen sind
unsafe extern "C" fn purin_frame(fighter: &mut L2FighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id < 8 && DARK_ARROW_STACKS[entry_id] > 0 {
            if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_ALL) {
                // Kleiner visueller Funken bei Treffern, solange Stacks aktiv sind
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_damage_purple"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.7, true);
            }
        }
    }
}

pub fn install() {
    Agent::new("purin")
        .game_acmd("game_attackhi4", purin_attackhi4, Default)
        .game_acmd("game_attacklw4", purin_attacklw4, Default)
        .on_line(Main, purin_frame)
        .install();
}
