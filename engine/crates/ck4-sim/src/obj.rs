use crate::types::GameState;
use ck4_formats::Keen4Assets;
use serde::{Deserialize, Serialize};

pub const MAX_ACTORS: usize = 100;

// Object class IDs (`obclass`) matching `KEEN4.EXE` / `K4_MOD06..12`:
pub const CLASS_NOTHING: i16 = 0;
pub const CLASS_INERT: i16 = 1;
pub const CLASS_KEEN: i16 = 2;
pub const CLASS_KEEN_SHOT: i16 = 3;
pub const CLASS_BONUS_ITEM: i16 = 4;
pub const CLASS_POISON_SLUG: i16 = 5;
pub const CLASS_COUNCIL_MEMBER: i16 = 6;
pub const CLASS_EGG: i16 = 8;
pub const CLASS_MAD_MUSHROOM: i16 = 9;
pub const CLASS_ARACHNUT: i16 = 10;
pub const CLASS_SKYPEST: i16 = 11;
pub const CLASS_WORMOUTH: i16 = 12;
pub const CLASS_THUNDERCLOUD: i16 = 13;
pub const CLASS_BERKELOID: i16 = 14;
pub const CLASS_BOUNDER: i16 = 15;
pub const CLASS_INCHWORM: i16 = 16;
pub const CLASS_FOOT: i16 = 17;
pub const CLASS_LICK: i16 = 18;
pub const CLASS_MIMROCK: i16 = 19;
pub const CLASS_PLATFORM: i16 = 20;
pub const CLASS_DOPEFISH: i16 = 21;
pub const CLASS_SCHOOLFISH: i16 = 22;
pub const CLASS_WATER_SPRITE: i16 = 23;
pub const CLASS_PRINCESS_LINDSEY: i16 = 24;
pub const CLASS_LIGHTNING: i16 = 25;
pub const CLASS_TREASURE_EATER: i16 = 26;
pub const CLASS_BLUE_BIRD: i16 = 27;
pub const CLASS_WETSUIT: i16 = 30;
pub const CLASS_ENEMY_SHOT: i16 = 31;
pub const CLASS_MINE: i16 = 32;
pub const CLASS_STUNNED: i16 = 33; // 0x21
pub const CLASS_WORLD_FLAG: i16 = 34; // 0x22

// Active flags (`active`):
pub const ACTIVE_NO: i16 = 0;
pub const ACTIVE_YES: i16 = 1;
pub const ACTIVE_ALWAYS: i16 = 2;
pub const ACTIVE_REMOVABLE: i16 = 3;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ExtraSprite {
    pub x: i32,
    pub y: i32,
    pub shapenum: i16,
    pub priority: i16,
}

/// Faithful Rust representation of `objtype` (`0x4C` bytes in `K4_MOD04..12`).
/// NOTE: `x` and `y` use true geometric meaning (`x` = horizontal global `1/256 tile`,
/// `y` = vertical global `1/256 tile`), resolving `k4_m6.h`'s swapped field names!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Obj {
    pub used: bool,
    pub obclass: i16,
    pub active: i16,
    pub needtoredraw: i16,
    pub clipping: i16,
    pub nothink: i16,
    pub x: i32,
    pub y: i32,
    pub xdir: i16,
    pub ydir: i16,
    pub xmove: i32,
    pub ymove: i32,
    pub xspeed: i32,
    pub yspeed: i32,
    pub ticcount: i32,
    pub state: u16,
    pub shapenum: i16,
    pub priority: i16,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub midx: i32,
    pub tileleft: i32,
    pub tiletop: i32,
    pub tileright: i32,
    pub tilebottom: i32,
    pub tilemidx: i32,
    pub hitnorth: i16,
    pub hiteast: i16,
    pub hitsouth: i16,
    pub hitwest: i16,
    pub temp1: i32,
    pub temp2: i32,
    pub temp3: i32,
    pub temp4: i32,
    pub extra_sprite: Option<ExtraSprite>,
    pub extra_sprite2: Option<ExtraSprite>,
    #[serde(default)]
    pub placed_sprite: Option<ExtraSprite>,
    #[serde(default)]
    pub sprite_order: u64,
    #[serde(default)]
    pub prev: Option<usize>,
    #[serde(default)]
    pub next: Option<usize>,
}

impl Default for Obj {
    fn default() -> Self {
        Self {
            used: false,
            obclass: CLASS_NOTHING,
            active: ACTIVE_NO,
            needtoredraw: 0,
            clipping: 0,
            nothink: 0,
            x: 0,
            y: 0,
            xdir: 0,
            ydir: 0,
            xmove: 0,
            ymove: 0,
            xspeed: 0,
            yspeed: 0,
            ticcount: 0,
            state: 0,
            shapenum: 0,
            priority: 0,
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
            midx: 0,
            tileleft: 0,
            tiletop: 0,
            tileright: 0,
            tilebottom: 0,
            tilemidx: 0,
            hitnorth: 0,
            hiteast: 0,
            hitsouth: 0,
            hitwest: 0,
            temp1: 0,
            temp2: 0,
            temp3: 0,
            temp4: 0,
            extra_sprite: None,
            extra_sprite2: None,
            placed_sprite: None,
            sprite_order: 0,
            prev: None,
            next: None,
        }
    }
}

impl Obj {
    /// Updates cached global & tile bounding boxes from `SpriteMeta` (`xl..yh`).
    pub fn recompute_bounds(&mut self, assets: &Keen4Assets) {
        let Some(idx) = (self.shapenum as usize).checked_sub(ck4_formats::egagraph::START_SPRITES) else {
            return;
        };
        let Some(meta) = (self.shapenum > 0).then(|| assets.ega.sprite_table.get(idx)).flatten() else {
            return;
        };
        let x = self.x as u16;
        let y = self.y as u16;
        let left = x.wrapping_add(meta.xl as u16);
        let top = y.wrapping_add(meta.yl as u16);
        let right = x.wrapping_add(meta.xh as u16);
        let bottom = y.wrapping_add(meta.yh as u16);
        let midx = left.wrapping_add(right.wrapping_sub(left) >> 1);
        self.left = left as i32;
        self.top = top as i32;
        self.right = right as i32;
        self.bottom = bottom as i32;
        self.midx = midx as i32;
        self.tileleft = (left >> 8) as i32;
        self.tiletop = (top >> 8) as i32;
        self.tileright = (right >> 8) as i32;
        self.tilebottom = (bottom >> 8) as i32;
        self.tilemidx = (midx >> 8) as i32;
    }

    /// Updates ONLY the sprite pixel bounds & `midx` without altering tile bounds (`K4_MOD06.C:FullClipToWalls`).
    pub fn recompute_sprite_box_only(&mut self, assets: &Keen4Assets) {
        let Some(idx) = (self.shapenum as usize).checked_sub(ck4_formats::egagraph::START_SPRITES) else {
            return;
        };
        let Some(meta) = (self.shapenum > 0).then(|| assets.ega.sprite_table.get(idx)).flatten() else {
            return;
        };
        let x = self.x as u16;
        let y = self.y as u16;
        let left = x.wrapping_add(meta.xl as u16);
        let top = y.wrapping_add(meta.yl as u16);
        let right = x.wrapping_add(meta.xh as u16);
        let bottom = y.wrapping_add(meta.yh as u16);
        let midx = left.wrapping_add(right.wrapping_sub(left) >> 1);
        self.left = left as i32;
        self.top = top as i32;
        self.right = right as i32;
        self.bottom = bottom as i32;
        self.midx = midx as i32;
    }
}

/// Port of `K4_MOD04.C:Func8EE0` (`InitObjArray`).
/// Index 0 is always `player`, index 1 is always `scoreobj`.
pub fn init_obj_array(state: &mut GameState) {
    state.objs.clear();
    state.objs.push(Obj {
        used: true,
        active: ACTIVE_YES,
        clipping: 1,
        prev: None,
        next: Some(1),
        ..Default::default()
    });
    state.objs.push(Obj {
        used: true,
        active: ACTIVE_YES,
        clipping: 1,
        prev: Some(0),
        next: None,
        ..Default::default()
    });
    state.last_obj = Some(1);
    state.obj_free_head = None;
}

/// Records a fatal C `Quit(...)` message once and halts simulation.
pub fn quit_game(state: &mut GameState, msg: &str) {
    if state.fatal_error.is_none() {
        state.fatal_error = Some(msg.to_string());
    }
}

fn alloc_obj_slot(state: &mut GameState) -> Option<usize> {
    let pos = if let Some(head) = state.obj_free_head {
        if head >= state.objs.len() {
            state.obj_free_head = None;
            return None;
        }
        state.obj_free_head = state.objs[head].prev;
        head
    } else if state.objs.len() < MAX_ACTORS {
        let p = state.objs.len();
        state.objs.push(Obj::default());
        p
    } else {
        return None;
    };

    let tail = state.last_obj.unwrap_or(0);
    if tail >= state.objs.len() {
        return None;
    }

    state.objs[pos] = Obj {
        used: true,
        active: ACTIVE_YES,
        clipping: 1,
        prev: Some(tail),
        next: None,
        ..Default::default()
    };
    state.objs[tail].next = Some(pos);
    state.last_obj = Some(pos);
    Some(pos)
}

/// Port of `K4_MOD04.C:Func8F53(0)` (`GetNewObj(false)`). Calls `quit_game` when full.
pub fn get_new_obj(state: &mut GameState) -> Option<usize> {
    let slot = alloc_obj_slot(state);
    if slot.is_none() {
        quit_game(state, "GetNewObj: No free spots in objarray!");
    }
    slot
}

/// Port of `K4_MOD04.C:Func8F53(1)` (`GetNewObj(true)`). Returns `None` (`&g_dummyobj`) when full.
pub fn get_new_obj_or_dummy(state: &mut GameState) -> Option<usize> {
    alloc_obj_slot(state)
}

/// Port of `K4_MOD04.C:Func8FCD` (`RemoveObj`). Removing index 0 triggers `quit_game`.
/// Unlinks from the active list and pushes onto the LIFO `obj_free_head`, preserving `next`.
pub fn remove_obj(state: &mut GameState, idx: usize) {
    if idx == 0 {
        quit_game(state, "RemoveObj: Tried to remove the player!");
        return;
    }
    if idx >= state.objs.len() {
        return;
    }
    let prev = state.objs[idx].prev;
    let next = state.objs[idx].next;
    if state.last_obj == Some(idx) {
        state.last_obj = prev;
    } else if let Some(n) = next {
        if n < state.objs.len() {
            state.objs[n].prev = prev;
        }
    }
    if let Some(p) = prev {
        if p < state.objs.len() {
            state.objs[p].next = next;
        }
    }
    let gone = &mut state.objs[idx];
    gone.used = false;
    gone.extra_sprite = None;
    gone.extra_sprite2 = None;
    gone.placed_sprite = None;
    gone.sprite_order = 0;
    gone.prev = state.obj_free_head;
    state.obj_free_head = Some(idx);
}

/// Rebuilds the LIFO `obj_free_head` chain from any unused slots `>= 2`.
pub fn rebuild_obj_free_list(state: &mut GameState) {
    let mut head = None;
    for i in (2..state.objs.len()).rev() {
        if !state.objs[i].used {
            state.objs[i].prev = head;
            head = Some(i);
        }
    }
    state.obj_free_head = head;
}

/// Rebuilds `prev`/`next`/`last_obj` in slot order for legacy v2 saves without link metadata.
pub fn rebuild_obj_links(state: &mut GameState) {
    if state.objs.is_empty() {
        state.last_obj = None;
        state.obj_free_head = None;
        return;
    }
    for ob in &mut state.objs {
        ob.prev = None;
        ob.next = None;
    }
    let mut tail = 0usize;
    for i in 1..state.objs.len() {
        if i == 1 || state.objs[i].used {
            state.objs[tail].next = Some(i);
            state.objs[i].prev = Some(tail);
            tail = i;
        }
    }
    state.last_obj = Some(tail);
    rebuild_obj_free_list(state);
}
