use macroquad::prelude::*;

enum Moveable {
    Player,
    Enemy,
}

pub struct Player {
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub ducked: bool,
    pub jumped: i32,
    pub max_jumps: i32,
    pub body: Body,
}

pub struct Body {
    pub shape: (f32, f32),
    pub speed: Vec2,
    pub top_speed: f32,
    pub facing_right: bool,
    pub position: Vec2,
    pub is_on_floor: bool,
}

impl Player {
    pub fn draw(&self, cam_x: f32) {
        let mut adjusted_height = 0.0;
        if self.ducked {
            adjusted_height = 25.0;
        }
        draw_line(
            self.body.position.x - cam_x,
            self.body.position.y,
            self.body.position.x + self.body.speed.x - cam_x,
            self.body.position.y - 30.0 + adjusted_height,
            10.0,
            ORANGE,
        );
        draw_line(
            self.body.position.x - cam_x,
            self.body.position.y,
            self.body.position.x + self.body.speed.x - cam_x,
            self.body.position.y - (30.0 / self.max_health) * self.health + adjusted_height,
            10.0,
            PURPLE,
        );
    }

    pub fn new(name: String) -> Player {
        Player {
            name,
            health: 6.0,
            max_health: 6.0,
            ducked: false,
            jumped: 0,
            max_jumps: 2,
            body: Body {
                facing_right: bool,
                position: Vec2::new(50.0, 50.0),
                shape: (10.0, 30.0),
                is_on_floor: false,
                speed: Vec2::new(0.0, 0.0),
                top_speed: 12.0,
            },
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
impl Collidable for Player {
    fn position(&self) -> Vec2 {
        self.body.position
    }
    fn shape(&self) -> (f32, f32) {
        self.body.shape
    }
}

#[derive(PartialEq)]
pub struct Enemy {
    pub position: Vec2,
    pub health: f32,
    pub max_health: f32,
    pub name: String,
    pub shape: (f32, f32),
    pub attack_power: f32,
}

implement_collidable!(impl for Enemy);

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
        attack_power: f32,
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

    pub fn do_action(&mut self, action: Action) {
        match action {
            Action::Left => self.position.x -= 5.0,
            Action::Right => self.position.x += 5.0,
            Action::Jump => self.position.y -= 5.0,
            Action::Shoot => self.position.x -= 5.0,
        }
    }
}

pub enum Action {
    Left,
    Right,
    Jump,
    Shoot,
}

pub struct Bullet {
    pub position: Vec2,
    pub damage: f32,
    pub facing_right: bool,
    pub shape: (f32, f32),
}

implement_collidable!(impl for Bullet);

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

fn get_type<T>(_: &T) -> &str {
    std::any::type_name::<T>()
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
