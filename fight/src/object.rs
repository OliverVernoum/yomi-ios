use crate::{maths::round, num, Num};
use gdnative::prelude::*;

#[derive(ToVariant)]
enum Facing {
    Left,
    Right,
}

#[derive(ToVariant)]
struct ObjectData {
    position_float: Vector2,
    position_x: i32,
    position_y: i32,
    vel_x: String,
    vel_y: String,
    facing: i32,
    grounded: bool,
    snap_to_ground: bool,
}

#[derive(ToVariant)]
struct Data {
    object_data: ObjectData,
}

/// Position, speed and forces of one fighter or projectile. The floor is y = 0, up is negative.
#[derive(Clone)]
struct Body {
    x: Num,
    y: Num,
    vel_x: Num,
    vel_y: Num,
    force_x: Num,
    force_y: Num,
    pushback: Num,
    gravity: Num,
    gravity_modifier: Num,
    ground_friction: Num,
    air_friction: Num,
    max_ground_speed: Num,
    max_air_speed: Num,
    max_fall_speed: Num,
    facing: i32,
    grounded: bool,
    snap: bool,
}

impl Body {
    fn step(&mut self, x: Num, y: Num) {
        self.x += x;
        self.y += y;
        if self.snap && self.y > 0 {
            self.y = Num::ZERO;
        }
    }

    /// A push into the floor does nothing while standing on it.
    fn push(&mut self, x: Num, y: Num) {
        self.force_x += x;
        if !(self.grounded && y > 0) {
            self.force_y += y;
        }
    }

    fn use_forces(&mut self) {
        self.vel_x += self.force_x;
        self.vel_y += self.force_y;
        self.force_x = Num::ZERO;
        self.force_y = Num::ZERO;
    }

    fn update_grounded(&mut self) {
        self.grounded = self.y >= 0;
    }

    fn stop_falling(&mut self) {
        if self.grounded && self.vel_y > 0 {
            self.vel_y = Num::ZERO;
        }
    }

    fn fall(&mut self, gravity: Num, max: Num) {
        if !self.grounded && self.vel_y < max {
            self.force_y += gravity * self.gravity_modifier;
        }
    }
}

fn slowed(speed: Num, friction: Num) -> Num {
    if speed.abs() <= friction {
        speed
    } else {
        speed - speed * friction
    }
}

#[derive(NativeClass)]
#[inherit(Reference)]
pub struct FGObject {
    #[property]
    id: i64,
    body: Body,
}

#[methods]
impl FGObject {
    fn new(_owner: &Reference) -> Self {
        let zero = Num::ZERO;
        Self {
            id: 1,
            body: Body {
                x: zero,
                y: zero,
                vel_x: zero,
                vel_y: zero,
                force_x: zero,
                force_y: zero,
                pushback: zero,
                gravity: Num::ONE,
                gravity_modifier: Num::ONE,
                ground_friction: Num::ONE,
                air_friction: Num::ONE,
                max_ground_speed: Num::ONE,
                max_air_speed: Num::ONE,
                max_fall_speed: Num::ONE,
                facing: 1,
                grounded: true,
                snap: true,
            },
        }
    }

    #[method]
    fn get_data(&self) -> Data {
        let b = &self.body;
        let (x, y) = (round(b.x), round(b.y));
        Data {
            object_data: ObjectData {
                facing: b.facing,
                grounded: b.grounded,
                position_float: Vector2::new(b.x.round().to_num(), b.y.round().to_num()),
                position_x: x,
                position_y: y,
                snap_to_ground: b.snap,
                vel_x: b.vel_x.to_string(),
                vel_y: b.vel_y.to_string(),
            },
        }
    }
    #[method]
    fn copy_to(&self, other: Instance<FGObject>) {
        unsafe { other.assume_safe() }.map_mut(|o, _| (o.id, o.body) = (self.id, self.body.clone())).unwrap();
    }

    #[method]
    fn set_gravity(&mut self, gravity: String) {
        self.body.gravity = num(&gravity);
    }
    #[method]
    fn set_gravity_modifier(&mut self, modifier: String) {
        self.body.gravity_modifier = num(&modifier);
    }
    #[method]
    fn set_ground_friction(&mut self, friction: String) {
        self.body.ground_friction = num(&friction);
    }
    #[method]
    fn set_air_friction(&mut self, friction: String) {
        self.body.air_friction = num(&friction);
    }
    #[method]
    fn set_max_ground_speed(&mut self, speed: String) {
        self.body.max_ground_speed = num(&speed);
    }
    #[method]
    fn set_max_air_speed(&mut self, speed: String) {
        self.body.max_air_speed = num(&speed);
    }
    #[method]
    fn set_max_fall_speed(&mut self, speed: String) {
        self.body.max_fall_speed = num(&speed);
    }
    #[method]
    fn set_facing(&mut self, facing: i32) {
        if facing.abs() == 1 {
            self.body.facing = facing;
        }
    }
    #[method]
    fn get_facing(&self) -> Facing {
        if self.body.facing < 0 { Facing::Left } else { Facing::Right }
    }
    #[method]
    fn set_grounded(&mut self, grounded: bool) {
        self.body.grounded = grounded;
    }
    #[method]
    fn is_grounded(&self) -> bool {
        self.body.grounded
    }
    #[method]
    fn update_grounded(&mut self) {
        self.body.update_grounded();
    }
    #[method]
    fn set_snap_to_ground(&mut self, snap: bool) {
        self.body.snap = snap;
    }
    #[method]
    fn get_snap_to_ground(&self) -> bool {
        self.body.snap
    }

    #[method]
    fn set_x(&mut self, x: i32) {
        self.body.x = Num::from_num(x);
    }
    #[method]
    fn set_y(&mut self, y: i32) {
        self.body.y = Num::from_num(y);
    }
    #[method]
    fn set_position(&mut self, x: i32, y: i32) {
        self.set_x(x);
        self.set_y(y);
    }
    #[method]
    fn set_position_str(&mut self, x: String, y: String) {
        (self.body.x, self.body.y) = (num(&x), num(&y));
    }
    #[method]
    fn set_vel(&mut self, x: String, y: String) {
        (self.body.vel_x, self.body.vel_y) = (num(&x), num(&y));
    }
    #[method]
    fn get_x_vel_int(&self) -> i32 {
        round(self.body.vel_x)
    }
    #[method]
    fn reset_momentum(&mut self) {
        let b = &mut self.body;
        b.vel_x = Num::ZERO;
        b.vel_y = Num::ZERO;
        b.force_x = Num::ZERO;
        b.force_y = Num::ZERO;
    }

    #[method]
    fn move_directly(&mut self, x: i32, y: i32) {
        self.body.step(Num::from_num(x), Num::from_num(y));
    }
    #[method]
    fn move_directly_str(&mut self, x: String, y: String) {
        self.body.step(num(&x), num(&y));
    }
    #[method]
    fn move_directly_relative(&mut self, x: i32, y: i32) {
        self.body.step(Num::from_num(x) * Num::from_num(self.body.facing), Num::from_num(y));
    }
    #[method]
    fn move_directly_relative_str(&mut self, x: String, y: String) {
        self.body.step(num(&x) * Num::from_num(self.body.facing), num(&y));
    }

    #[method]
    fn apply_force(&mut self, x: i32, y: i32) {
        self.body.push(Num::from_num(x), Num::from_num(y));
    }
    #[method]
    fn apply_force_str(&mut self, x: String, y: String) {
        self.body.push(num(&x), num(&y));
    }
    #[method]
    fn apply_force_relative(&mut self, x: i32, y: i32) {
        self.body.push(Num::from_num(x) * Num::from_num(self.body.facing), Num::from_num(y));
    }
    #[method]
    fn apply_force_relative_str(&mut self, x: String, y: String) {
        self.body.push(num(&x) * Num::from_num(self.body.facing), num(&y));
    }

    #[method]
    fn apply_forces(&mut self) {
        let b = &mut self.body;
        b.use_forces();
        let max = if b.grounded { b.max_ground_speed } else { b.max_air_speed };
        if b.vel_x.abs() > max {
            b.vel_x = b.vel_x.signum() * max;
        }
        if !b.grounded && b.vel_y > b.max_fall_speed {
            b.vel_y = b.max_fall_speed;
        }
        b.step(b.vel_x, b.vel_y);
        b.update_grounded();
        b.stop_falling();
        // Too slow to register once squared: standing still.
        if b.vel_x * b.vel_x + b.vel_y * b.vel_y == 0 {
            b.vel_x = Num::ZERO;
            b.vel_y = Num::ZERO;
        }
    }
    /// The floor check comes before the move here, unlike in apply_forces. The game relies on it.
    #[method]
    fn apply_forces_no_limit(&mut self) {
        let b = &mut self.body;
        b.use_forces();
        b.update_grounded();
        b.step(b.vel_x, b.vel_y);
        b.stop_falling();
    }

    #[method]
    fn apply_grav(&mut self) {
        self.body.fall(self.body.gravity, self.body.max_fall_speed);
    }
    #[method]
    fn apply_grav_custom(&mut self, gravity: String, max_fall_speed: String) {
        self.body.fall(num(&gravity), num(&max_fall_speed));
    }
    #[method]
    fn apply_fric(&mut self) {
        let b = &mut self.body;
        let (friction, max) = if b.grounded {
            (b.ground_friction, b.max_ground_speed)
        } else {
            (b.air_friction, b.max_air_speed)
        };
        let speed = b.vel_x.abs();
        b.vel_x = (speed - speed / max * friction) * b.vel_x.signum();
    }
    #[method]
    fn apply_x_fric(&mut self, friction: String) {
        self.body.vel_x = slowed(self.body.vel_x, num(&friction));
    }
    #[method]
    fn apply_y_fric(&mut self, friction: String) {
        self.body.vel_y = slowed(self.body.vel_y, num(&friction));
    }

    #[method]
    fn add_pushback(&mut self, pushback: String) {
        let pushback = num(&pushback);
        if self.body.pushback.abs() < 10 {
            self.body.pushback += pushback;
        }
    }
    #[method]
    fn reset_pushback(&mut self) {
        self.body.pushback = Num::ZERO;
    }
    #[method]
    fn apply_pushback(&mut self, facing: i32) {
        let b = &mut self.body;
        b.step(b.pushback * Num::from_num(facing), Num::ZERO);
        let left = b.pushback.abs() - Num::from_num(0.55);
        b.pushback = if left > 0 { left * b.pushback.signum() } else { Num::ZERO };
    }
}
