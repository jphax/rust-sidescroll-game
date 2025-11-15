use super::components::{Position, World, Name};

#[test]
fn test_world() {
    let mut world = World::new();

    let test_object = (
        Name(String::from("kaas")),
        Position{x: 0.1, y: 0.1}
    );

    world.insert((
        Name(String::from("test_object")), 
        Position{x: 1.0, y: 1.0}
    ));

    print!("grid: {:?}\n", world.entity_grid);

    world.insert(test_object);

    print!("grid: {:?}\n", world.entity_grid);

    println!("{}", world);
}