use std::cmp::Ordering;
use crate::inventory::{Inventory, ItemInventory};
use crate::package::Package;

mod inventory;
mod package;

fn main() {
    let mut inventory: ItemInventory<Package> = ItemInventory::new();

    let count = 50;
    for i in 0..count {
        let name = String::from("pkg") + i.to_string().as_str();
        let man = String::from("man") + i.to_string().as_str();
        inventory.add(
            Package::new_s(name, man, rand::random_range(1..10)));
    }


    let list = inventory.set();
    let over_3_kg = inventory.filter(|t| -> bool {
        t.weight > 3
    });

    println!("{:#?}", list);
    println!("Packages over 3kg: {:#?}", over_3_kg);

    let full_q = inventory.query(
        |p| -> bool { p.weight < 3 },
        |p| -> String { p.name.clone() },
        Ordering::Greater
    );
    println!("{:#?}", full_q);
}
