use std::collections::HashMap;
use std::io;

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
enum Direction {
    North,
    South,
    West,
    East,
}

struct Room {
    id: u32,
    name: String,
    item: Option<String>,
    exits: HashMap<Direction, u32>,
}

struct Player {
    position: u32,
    inventory: Vec<String>,
}

fn main() {
    let mut exits = HashMap::new();
    exits.insert(Direction::North, 2);
    exits.insert(Direction::West, 3);
    exits.insert(Direction::East, 4);
    let corridor = Room {
        id: 1,
        name: "corridor".to_string(),
        item: Some("boots".to_string()),
        exits: exits,
    };

    let mut exits = HashMap::new();
    exits.insert(Direction::South, 1);
    let bedroom = Room {
        id: 2,
        name: "bedroom".to_string(),
        item: Some("phone".to_string()),
        exits: exits,
    };

    let mut exits = HashMap::new();
    exits.insert(Direction::East, 1);
    let kitchen = Room {
        id: 3,
        name: "kitchen".to_string(),
        item: Some("knife".to_string()),
        exits: exits,
    };

    let mut exits = HashMap::new();
    exits.insert(Direction::West, 1);
    exits.insert(Direction::South, 5);
    let hall = Room {
        id: 4,
        name: "hall".to_string(),
        item: Some("batteries".to_string()),
        exits: exits,
    };

    let mut exits = HashMap::new();
    exits.insert(Direction::North, 4);
    let toilet = Room {
        id: 5,
        name: "toilet".to_string(),
        item: Some("paper".to_string()),
        exits: exits,
    };

    let mut world = HashMap::new();
    world.insert(1, corridor);
    world.insert(2, bedroom);
    world.insert(3, kitchen);
    world.insert(4, hall);
    world.insert(5, toilet);

    let mut tima = Player {
        position: 1,
        inventory: Vec::new(),
    };

    loop {
        println!("\n========================================");
        println!(
            "Current location: {}",
            world.get(&tima.position).unwrap().name.to_uppercase()
        );
        println!("Inventory: {:?}", tima.inventory);
        println!(
            "Item in this room: {:?}",
            world.get(&tima.position).unwrap().item
        );
        println!(
            "Available exits: {:#?}",
            world.get(&tima.position).unwrap().exits
        );
        println!("----------------------------------------");
        println!("Commands: [take] | [go] ");

        let mut answer: String = String::new();
        io::stdin().read_line(&mut answer).unwrap();

        let mut answer: String = answer.trim().to_string();

        if answer == "take" {
            let mut loot = world.get_mut(&tima.position).unwrap().item.take();
            if let Some(item) = loot {
                println!(">>> You picked up: {:?}", item);
                tima.inventory.push(item)
            } else {
                println!(">>> There is nothing to take here.");
            }
        } else if answer == "go" {
            println!("Choose direction (north, south, west, east) or [cancel]:");
            let mut dir_answer: String = String::new();
            io::stdin().read_line(&mut dir_answer).unwrap();

            match dir_answer.trim() {
                "north" => {
                    let mut ch_dir = world
                        .get(&tima.position)
                        .unwrap()
                        .exits
                        .get(&Direction::North);
                    if let Some(exits) = ch_dir {
                        tima.position = *exits;
                    } else {
                        println!(">>> You can't go that way!");
                    }
                }

                "south" => {
                    let mut ch_dir = world
                        .get(&tima.position)
                        .unwrap()
                        .exits
                        .get(&Direction::South);
                    if let Some(exits) = ch_dir {
                        tima.position = *exits;
                    } else {
                        println!(">>> You can't go that way!");
                    }
                }

                "west" => {
                    let mut ch_dir = world
                        .get(&tima.position)
                        .unwrap()
                        .exits
                        .get(&Direction::West);
                    if let Some(exits) = ch_dir {
                        tima.position = *exits;
                    } else {
                        println!(">>> You can't go that way!");
                    }
                }

                "east" => {
                    let mut ch_dir = world
                        .get(&tima.position)
                        .unwrap()
                        .exits
                        .get(&Direction::East);
                    if let Some(exits) = ch_dir {
                        tima.position = *exits;
                    } else {
                        println!(">>> You can't go that way!");
                    }
                }

                "cancel" => continue,
                _ => {
                    println!(">>> Unknown direction!");
                    continue;
                }
            }
        }
    }
}
