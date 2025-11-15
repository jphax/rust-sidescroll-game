use component_derive::Component;
use core::fmt;
use std::any::Any;

pub trait Component: Any + std::fmt::Debug {
    fn name(&self) -> &'static str;
}


#[derive(Debug, Clone, Component)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Component)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Component)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

#[derive(Debug, Component)]
pub struct Body {
    pub ducked: bool,
    pub shape: (f32, f32),
    pub is_on_floor: bool,
    pub facing: Facing
}

#[derive(Debug, Component)]
pub struct AIState {
    pub attitude: Attitude
}

#[derive(Debug, Component)]
pub enum Attitude {
    Neutral,
    Hostile,
    Friendly
}

#[derive(Debug, Component)]
pub enum Facing {
   Left,
   Right 
}

#[derive(Debug, Component)]
pub struct Name(pub String);



#[derive(Debug)]
pub struct World {
    ids: usize,
    pub entity_grid: Vec<Vec<Box<dyn Component>>>
}

pub trait IntoComponents {
    fn into_component_vec(self) -> Vec<Box<dyn Component>>;
}

macro_rules! impl_into_components {
    ($($T:ident),*) => {
        impl<$($T,)*> IntoComponents for ($($T,)*)
        where
            $($T: Component + 'static,)*
        {
            fn into_component_vec(self) -> Vec<Box<dyn Component>> {
                let ($($T,)*) = self;
                vec![
                    $(Box::new($T),)*
                ]
            }

        }
    };
}

impl_into_components!(T1);
impl_into_components!(T1, T2);
impl_into_components!(T1, T2, T3);
impl_into_components!(T1, T2, T3, T4);
impl_into_components!(T1, T2, T3, T4, T5);

impl World {
    pub fn new() -> Self {
        World {
            ids: 0,
            entity_grid: Vec::new(),
        }
    }

    pub fn insert<T: IntoComponents>(&mut self, components: T) {
        let component_vec = components.into_component_vec();
        self.entity_grid.push(component_vec);
        self.ids += 1;
    }
}


impl fmt::Display for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "world with {} entities:", self.ids)?;
        for (i, entity) in self.entity_grid.iter().enumerate() {
            writeln!(f, "Entity {}: {} components", i, entity.len())?;
            for component in entity {
                writeln!(f, "   {}: {:?}",component.name(), component)?;
            }
        }
        Ok(())
    }
}





