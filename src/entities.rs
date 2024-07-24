use macroquad::prelude::*;

pub use crate::entities::player::Player;
pub use crate::helpers::{draw_with_health, get_type};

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

pub struct Life {
    pub health: f32,
    pub max_health: f32,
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

macro_rules! implement_collidable {
    (impl for $t:ty) => {
        impl Collidable for $t {
            fn position(&self) -> Vec2 {
                self.body.position
            }
            fn shape(&self) -> (f32, f32) {
                self.body.shape
            }
        }
    };
}

#[derive(PartialEq)]
pub struct Enemy {
    pub life: Life,
    pub name: String,
    pub attack_power: f32,
    pub body: Body,
}

implement_collidable!(impl for Enemy);

impl Damageable for Enemy {
    fn die(&mut self) {
        self.body.shape = (self.body.shape.1, self.body.shape.0);
    }
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, amount: f32) -> f32 {
        self.health = amount;
        amount
    }
}

impl Enemy {
    pub fn draw(&self, cam_x: f32) {
        draw_with_health(&self.body, cam_x, self.max_health, self.health);
    }

    pub fn create(
        position: Vec2,
        health: f32,
        shape: (f32, f32),
        name: String,
        attack_power: f32,
    ) -> Enemy {
        Enemy {
            name,
            life: Life {
                health,
                max_health: health,
            },
            attack_power,
            body: Body::new(position, shape),
        }
    }
}

pub enum Action {
    Left,
    Right,
    Jump,
}

pub struct Bullet {
    pub position: Vec2,
    pub damage: f32,
    pub facing_right: bool,
    pub shape: (f32, f32),
}

impl Collidable for Bullet {
    fn position(&self) -> Vec2 {
        self.position
    }
    fn shape(&self) -> (f32, f32) {
        self.shape
    }
}

impl Bullet {
    pub fn create(position: Vec2, damage: f32, facing_right: bool, shape: (f32, f32)) -> Bullet {
        Bullet {
            position,
            damage,
            facing_right,
            shape,
        }
    }
    pub fn advance(&mut self, step: f32) {
        match self.facing_right {
            true => self.position.x += step,
            false => self.position.x -= step,
        }
    }

    pub fn draw(&self, cam_x: f32) {
        draw_line(
            self.position.x - cam_x - 5.0,
            self.position.y,
            self.position.x - cam_x + 5.0,
            self.position.y,
            10.0,
            WHITE,
        );
    }
}

pub trait Collidable {
    fn position(&self) -> Vec2;
    fn shape(&self) -> (f32, f32);

    fn detect_collision(&self, other: &impl Collidable) -> bool {
        let dxdy = self.get_deltas(other);
        let the_type = get_type(&self);
        if the_type == "&sidescroll::entities::Bullet" {
            println!("{dxdy:?}");
            println!("{:?}", self.position());
        }
        dxdy.x <= 5.0 && dxdy.y <= 5.0
    }

    fn get_deltas(&self, other: &impl Collidable) -> Vec2 {
        let dy;
        let dx;
        if self.position().y < other.position().y {
            dy = (other.position().y - other.shape().1) - self.position().y;
        } else {
            dy = (self.position().y - self.shape().1) - other.position().y;
        }

        if self.position().x > other.position().x {
            dx = (self.position().x - (self.shape().0 / 2.0))
                - (other.position().x + (other.shape().0 / 2.0));
        } else {
            dx = (other.position().x - (other.shape().0 / 2.0))
                - (self.position().x + (self.shape().0 / 2.0));
        }

        Vec2::new(dx, dy)
    }
}

pub trait Damageable {
    fn health(&self) -> f32;
    fn set_health(&mut self, amount: f32) -> f32;
    fn die(&mut self);

    fn take_damage(&mut self, damage: f32) -> f32 {
        let current = self.health();
        if current <= damage {
            self.die();
            self.set_health(0.0)
        } else {
            self.set_health(self.health() - damage)
        }
    }
}
