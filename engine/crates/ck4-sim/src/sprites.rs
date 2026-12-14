use crate::types::{Actor, ActorKind, KeenAction, KeenState};

// Sprite chunk IDs verified from work/keen4.bin state tables (STARTSPRITES = 124)
pub const SPR_SCOREBOX: usize = 253;

// Keen level animations
pub const SPR_KEEN_STAND_R: usize = 130;
pub const SPR_KEEN_STAND_L: usize = 138;
pub const SPR_KEEN_WALK_R: [usize; 4] = [131, 132, 133, 134];
pub const SPR_KEEN_WALK_L: [usize; 4] = [139, 140, 141, 142];
pub const SPR_KEEN_JUMP_R: [usize; 3] = [135, 136, 137];
pub const SPR_KEEN_JUMP_L: [usize; 3] = [143, 144, 145];
pub const SPR_KEEN_LOOKUP: usize = 146;
pub const SPR_KEEN_DUCK: usize = 160;
pub const SPR_KEEN_DIE: [usize; 2] = [162, 163];
pub const SPR_KEEN_SHOOT_R: usize = 172;
pub const SPR_KEEN_SHOOT_L: usize = 167;
pub const SPR_KEEN_SHOOT_UP: usize = 171;
pub const SPR_KEEN_POLE: [usize; 3] = [180, 181, 182];
pub const SPR_KEEN_POGO_R_BOUNCE: usize = 211;
pub const SPR_KEEN_POGO_R_AIR: usize = 212;
pub const SPR_KEEN_POGO_L_BOUNCE: usize = 213;
pub const SPR_KEEN_POGO_L_AIR: usize = 214;
pub const SPR_KEEN_SWIM_R: [usize; 4] = [207, 208, 209, 210];
pub const SPR_KEEN_SWIM_L: [usize; 4] = [203, 204, 205, 206];

pub const SPR_STUN_STARS: [usize; 3] = [164, 165, 166];
pub const SPR_STUNNER_SHOT: [usize; 4] = [174, 175, 176, 177];

// World map Keen base arrays (g_15be, g_15ce, g_15d6)
const WORLD_WALK_BASES: [usize; 8] = [256, 262, 274, 268, 259, 253, 265, 271]; // N, NE, E, SE, S, SW, W, NW
const WORLD_WALK_SEQ: [usize; 4] = [2, 3, 1, 3];
const WORLD_SWIM_BASES: [usize; 8] = [280, 288, 282, 290, 284, 292, 286, 294];
pub const SPR_WORLD_FLAG: usize = 296;

pub fn world_keen_sprite(dir: u8, walk_ticks: u32, swimming: bool) -> usize {
    let dir_idx = (dir as usize) % 8;
    if swimming {
        let base = WORLD_SWIM_BASES[dir_idx];
        let step = ((walk_ticks / 8) as usize) & 1;
        return base + step;
    }
    let base = WORLD_WALK_BASES[dir_idx];
    if walk_ticks == 0 {
        return base + 2;
    }
    let step = ((walk_ticks / 5) as usize) % 4;
    base + WORLD_WALK_SEQ[step]
}

pub fn keen_level_sprite(keen: &KeenState) -> usize {
    match keen.action {
        KeenAction::Dead => SPR_KEEN_DIE[((keen.anim_tick / 8) as usize) & 1],
        KeenAction::Shoot => {
            if keen.facing > 0 {
                SPR_KEEN_SHOOT_R
            } else {
                SPR_KEEN_SHOOT_L
            }
        }
        KeenAction::Pogo => {
            let bounce = keen.vy < -2.4;
            if keen.facing >= 0 {
                if bounce {
                    SPR_KEEN_POGO_R_BOUNCE
                } else {
                    SPR_KEEN_POGO_R_AIR
                }
            } else if bounce {
                SPR_KEEN_POGO_L_BOUNCE
            } else {
                SPR_KEEN_POGO_L_AIR
            }
        }
        KeenAction::Pole => SPR_KEEN_POLE[((keen.anim_tick / 6) as usize) % 3],
        KeenAction::Swim => {
            let f = ((keen.anim_tick / 8) as usize) % 4;
            if keen.facing >= 0 {
                SPR_KEEN_SWIM_R[f]
            } else {
                SPR_KEEN_SWIM_L[f]
            }
        }
        KeenAction::Duck => SPR_KEEN_DUCK,
        KeenAction::LookUp => SPR_KEEN_LOOKUP,
        KeenAction::Jump => {
            if keen.facing >= 0 {
                SPR_KEEN_JUMP_R[0]
            } else {
                SPR_KEEN_JUMP_L[0]
            }
        }
        KeenAction::Fall => {
            if keen.facing >= 0 {
                SPR_KEEN_JUMP_R[2]
            } else {
                SPR_KEEN_JUMP_L[2]
            }
        }
        KeenAction::Walk => {
            let f = ((keen.anim_tick / 5) as usize) % 4;
            if keen.facing >= 0 {
                SPR_KEEN_WALK_R[f]
            } else {
                SPR_KEEN_WALK_L[f]
            }
        }
        KeenAction::Stand => {
            if keen.facing >= 0 {
                SPR_KEEN_STAND_R
            } else {
                SPR_KEEN_STAND_L
            }
        }
    }
}

pub fn collectible_sprite(info_id: u16, anim_tick: u64) -> usize {
    let phase = ((anim_tick / 14) & 1) as usize;
    let base = match info_id {
        57 => 242, // Red gem
        58 => 244, // Yellow gem
        59 => 246, // Blue gem
        60 => 248, // Green gem
        61 => 227, // Lifewater drop
        62 => 229, // 100 pts Soda
        63 => 231, // 200 pts Gum
        64 => 233, // 500 pts Choco
        65 => 235, // 1000 pts Jawbreaker
        66 => 237, // 2000 pts Doughnut
        67 => 239, // 5000 pts Ice cream
        68 => 251, // Neural Stunner ammo
        _ => 229,
    };
    base + phase
}

pub fn actor_sprite(actor: &Actor, anim_tick: u64) -> Option<usize> {
    if !actor.active {
        return None;
    }
    let phase = ((anim_tick / 10) & 1) as usize;
    let chunk = match actor.kind {
        ActorKind::PoisonSlug => {
            if actor.stunned_ticks > 0 {
                323
            } else if actor.dir >= 0 {
                315 + (phase % 2)
            } else {
                320 + (phase % 2)
            }
        }
        ActorKind::MadMushroom => 325 + if actor.dir >= 0 { 2 } else { 0 } + (phase % 2),
        ActorKind::Bounder => {
            if actor.stunned_ticks > 0 {
                497
            } else if actor.vy < -0.5 {
                495
            } else if actor.dir >= 0 {
                496
            } else {
                495
            }
        }
        ActorKind::Lick => {
            if actor.stunned_ticks > 0 {
                479
            } else if actor.dir >= 0 {
                471 + phase
            } else {
                475 + phase
            }
        }
        ActorKind::Wormouth => {
            if actor.stunned_ticks > 0 {
                453
            } else if actor.dir >= 0 {
                445 + phase
            } else {
                443 + phase
            }
        }
        ActorKind::Skypest => {
            if actor.stunned_ticks > 0 {
                464
            } else {
                457 + ((anim_tick / 6) as usize % 3)
            }
        }
        ActorKind::Inchworm => 498,
        ActorKind::Arachnut => {
            if actor.stunned_ticks > 0 {
                342
            } else {
                338 + ((anim_tick / 6) as usize % 4)
            }
        }
        ActorKind::Mimrock => {
            if actor.stunned_ticks > 0 {
                392
            } else if actor.vx.abs() < 0.05 && actor.vy.abs() < 0.05 {
                388
            } else {
                389 + phase
            }
        }
        ActorKind::Berkeloid => {
            if actor.dir >= 0 {
                507 + phase
            } else {
                503 + phase
            }
        }
        ActorKind::BlueBird => {
            if actor.stunned_ticks > 0 {
                372
            } else if actor.dir >= 0 {
                367 + phase
            } else {
                371 + phase
            }
        }
        ActorKind::BlueBirdEgg => 362,
        ActorKind::CouncilMember => if actor.dir >= 0 { 356 + phase } else { 358 + phase },
        ActorKind::PrincessLindsey => 329 + phase,
        ActorKind::TreasureEater => 333 + (phase % 2),
        ActorKind::Dopefish => if actor.dir >= 0 { 404 + phase } else { 418 + phase },
        ActorKind::Schoolfish => {
            if actor.dir >= 0 {
                423 + phase
            } else {
                421 + phase
            }
        }
        ActorKind::WaterMine => 431 + phase,
        ActorKind::SpriteEnemy => {
            if actor.dir >= 0 {
                428 + phase
            } else {
                425 + phase
            }
        }
        ActorKind::MovingPlatform => 484,
        ActorKind::DroppingPlatform => 484,
        ActorKind::DartShooter(_) => return None,
        ActorKind::Dart => {
            if actor.vx.abs() > actor.vy.abs() {
                if actor.vx >= 0.0 {
                    384
                } else {
                    386
                }
            } else if actor.vy >= 0.0 {
                382
            } else {
                380
            }
        }
        ActorKind::Collectible(id) => collectible_sprite(id, anim_tick),
        ActorKind::Wetsuit => 430,
        ActorKind::StunnerShot => SPR_STUNNER_SHOT[(anim_tick as usize / 3) % 4],
        ActorKind::Slime => 324,
    };
    Some(chunk)
}
