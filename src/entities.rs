use macroquad::prelude::*;

#[derive(Debug)]
pub struct CollisionInfo {
    pub down: f32,
    pub right: f32,
    pub left: f32,
}

impl CollisionInfo {
    pub fn new(data: (f32, f32, f32)) -> CollisionInfo {
        return CollisionInfo {
            down: data.0,
            right: data.1,
            left: data.2,
        };
    }
}

pub struct Player {
    pub position: Vec2,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub shape: (f32, f32), 
    pub speed: Vec2,
    pub ducked: bool,
    pub facing_right: bool,
    pub is_on_floor: bool,
    pub jumped: i32,
    pub max_jumps: i32,
}

impl Player {
    pub fn draw(&self) {
        let mut adjusted_height = 0.0;
        if self.ducked {
            adjusted_height = 25.0;
        }
        draw_line(
            self.position.x,
            self.position.y,
            self.position.x + self.speed.x,
            self.position.y - 30.0 + adjusted_height,
            10.0,
            ORANGE,
        );
        draw_line(
            self.position.x,
            self.position.y,
            self.position.x + self.speed.x,
            self.position.y - (30.0 / self.max_health) * self.health + adjusted_height,
            10.0,
            PURPLE,
        );
    }

    pub fn new(name: String) -> Player {
        Player {
            position: Vec2::new(50.0, 50.0),
            name,
            health: 6.0,
            max_health: 6.0,
            shape: (10.0, 30.0),
            speed: Vec2::new(0.0, 0.0),
            ducked: false,
            facing_right: true,
            is_on_floor: false,
            jumped: 0,
            max_jumps: 2,
        }
    }
}

impl Damageable for Player {
    fn die(&mut self) {
       self.shape = (self.shape.1, self.shape.0); 
    }
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, amount: f32) -> f32 {
        self.health = amount;
        amount
    }
}

macro_rules! implement_collidable {
    (impl for $t:ty) => {
        impl Collidable for $t {
            fn position(&self) -> Vec2 {
                self.position
            }
            fn shape(&self) -> (f32, f32) {
                self.shape
            }
        }
    };
}

implement_collidable!(impl for Player);

#[derive(PartialEq)]
pub struct Enemy {
    pub position: Vec2,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub shape: (f32, f32),
    pub attack_power: f32,
}

impl Collidable for Enemy {
    fn position(&self) -> Vec2 {
        self.position
    }
    fn shape(&self) -> (f32, f32) {
        self.shape
    }
}

impl Damageable for Enemy {
    fn die(&mut self) {
       self.shape = (self.shape.1, self.shape.0); 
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
        if self.health > 0.0 {
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x,
                self.position.y - self.max_health * 5.0,
                10.0,
                RED,
            );
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x,
                self.position.y - self.health * 5.0,
                10.0,
                GREEN,
            );
        } else {
            draw_line(
                self.position.x - cam_x,
                self.position.y,
                self.position.x - cam_x - 30.0,
                self.position.y - 7.0,
                10.0,
                RED,
            );
        }
    }
    pub fn create(
        position: Vec2, 
        health: f32, 
        shape: (f32, f32), 
        name: String,
        attack_power: f32    
    ) -> Enemy {
        Enemy {
            name,
            health,
            max_health: health,
            position,
            shape,
            attack_power,
        }
    }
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
}

pub trait Collidable {
    fn position(&self) -> Vec2;
    fn shape(&self) -> (f32, f32);

    fn detect_collision(&self, other: &impl Collidable) -> bool {
        let dxdy = self.get_deltas(other);
        println!("{dxdy:?}");
        println!("{:?}", self.position());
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
            dx = (self.position().x - (self.shape().0/2.0)) 
                - (other.position().x + (other.shape().0/2.0));
        } else {
            dx = (other.position().x - (other.shape().0/2.0)) 
                - (self.position().x + (self.shape().0/2.0));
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
