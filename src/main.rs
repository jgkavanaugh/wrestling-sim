#[derive(Debug)]
struct WrestlerID(usize);
#[derive(Debug)]
struct PromotionID(usize);
#[derive(Debug)]
enum GenderType {
    Male,
    Female,
}
#[derive(Debug)]
enum Health {
    Healthy,
    Injured(u16),
}
#[derive(Debug)]
struct Wrestler {
    id: WrestlerID,
    name: String,
    athleticism: u8,
    charisma: u8,
    morale: u8,
    wins: u16,
    losses: u16,
    promotion_id: Option<PromotionID>,
    gender: GenderType,
    injury_status: Health,
}
#[derive(Debug)]
struct Promotion {
    id: PromotionID,
    name: String,
    popularity: u8,
}
#[derive(Default, Debug)]
struct World {
    wrestler_list: Vec<Wrestler>,
    promotion_list: Vec<Promotion>,
}

fn main() {
    //Create struct to contain world and create example promotions and wrestlers
    let mut world1 = World::default();

    world1.promotion_list.push(Promotion {
        id: PromotionID(world1.promotion_list.len()),
        name: "WWE".to_string(),
        popularity: 100,
    });

    world1.promotion_list.push(Promotion {
        id: PromotionID(world1.promotion_list.len()),
        name: "AEW".to_string(),
        popularity: 90,
    });

    world1.wrestler_list.push(Wrestler {
        id: WrestlerID(world1.wrestler_list.len()),
        name: "Roman Reigns".to_string(),
        athleticism: 70,
        charisma: 90,
        morale: 100,
        wins: 0,
        losses: 0,
        promotion_id: Some(PromotionID(0)),
        gender: GenderType::Male,
        injury_status: Health::Healthy,
    });

    world1.wrestler_list.push(Wrestler {
        id: WrestlerID(world1.wrestler_list.len()),
        name: "Kenny Omega".to_string(),
        athleticism: 85,
        charisma: 80,
        morale: 95,
        wins: 0,
        losses: 0,
        promotion_id: Some(PromotionID(1)),
        gender: GenderType::Male,
        injury_status: Health::Healthy,
    });

    world1.wrestler_list.push(Wrestler {
        id: WrestlerID(world1.wrestler_list.len()),
        name: "Jordynne Grace".to_string(),
        athleticism: 95,
        charisma: 60,
        morale: 80,
        wins: 0,
        losses: 0,
        promotion_id: None,
        gender: GenderType::Female,
        injury_status: Health::Healthy,
    });

    world1.wrestler_list.push(Wrestler {
        id: WrestlerID(world1.wrestler_list.len()),
        name: "Bronson Reed".to_string(),
        athleticism: 90,
        charisma: 70,
        morale: 0,
        wins: 0,
        losses: 0,
        promotion_id: Some(PromotionID(0)),
        gender: GenderType::Male,
        injury_status: Health::Injured(365),
    });

    println!("{world1:#?}")
}
