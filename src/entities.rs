use macroquad::prelude::*;

pub use crate::helpers::{draw_with_health, get_type};

pub mod bullet;
pub mod enemy;
pub mod player;

enum Moveable {
    Player,
    Enemy,
}

#[derive(PartialEq)]
pub struct Body {
    pub shape: (f32, f32),
    pub speed: Vec2,
    pub top_speed: f32,
    pub facing_right: bool,
    pub position: Vec2,
    pub is_on_floor: bool,
    pub ducked: bool,
}

impl Body {
    pub fn new(position: Vec2, shape: (f32, f32)) -> Body {
        Body {
            ducked: false,
            facing_right: true,
            position,
            shape,
            is_on_floor: false,
            speed: Vec2::new(0.0, 0.0),
            top_speed: 12.0,
        }
    }
}

#[derive(PartialEq)]
pub struct Life {
    pub health: f32,
    pub max_health: f32,
}

impl Life {
    pub fn take_damage(&mut self, damage: f32) -> f32 {
        let current = self.health;
        if current <= damage {
            self.health = 0.0;
        } else {
            self.health = self.health - damage;
        }
        self.health
    }
}

pub enum Action {
    Left,
    Right,
    Jump,
}

pub trait Collidable {
    fn get_body(&self) -> &Body;

    fn detect_collision(&self, other: &impl Collidable) -> bool {
        let dxdy = self.get_deltas(other);
        let the_type = get_type(&self);
        if the_type == "&sidescroll::entities::Bullet" {
            println!("{dxdy:?}");
            println!("{:?}", self.get_body().position);
        }
        dxdy.x <= 5.0 && dxdy.y <= 5.0
    }

    fn get_deltas(&self, other: &impl Collidable) -> Vec2 {
        let dy;
        let dx;
        let a = self.get_body();
        let b = other.get_body();
        if a.position.y < b.position.y {
            dy = (b.position.y - b.shape.1) - a.position.y;
        } else {
            dy = (a.position.y - a.shape.1) - b.position.y;
        }

        if a.position.x > b.position.x {
            dx = (a.position.x - (a.shape.0 / 2.0)) - (b.position.x + (b.shape.0 / 2.0));
        } else {
            dx = (b.position.x - (b.shape.0 / 2.0)) - (a.position.x + (a.shape.0 / 2.0));
        }

        Vec2::new(dx, dy)
    }

    fn get_signed_deltas(&self, other: &impl Collidable) -> Vec2 {
        let dy;
        let dx;
        let a = self.get_body();
        let b = other.get_body();
        if a.position.y < b.position.y {
            dy = -((b.position.y - b.shape.1) - a.position.y);
        } else {
            dy = (a.position.y - a.shape.1) - b.position.y;
        }

        if a.position.x > b.position.x {
            dx = -(a.position.x - (a.shape.0 / 2.0) - (b.position.x + (b.shape.0 / 2.0)));
        } else {
            dx = (b.position.x - (b.shape.0 / 2.0)) - (a.position.x + (a.shape.0 / 2.0));
        }

        Vec2::new(dx, dy)
    }
}

pub trait Damageable {
    fn get_life(&mut self) -> &mut Life;

    fn die(&mut self) -> String;

    fn take_damage(&mut self, damage: f32);

    fn is_alive(&mut self) -> bool {
        self.get_life().health > 0.0
    }
}
