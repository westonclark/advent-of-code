struct ItemOccurances {
    id: u64,
    count: u64,
}

fn main() {
    let mut items: Vec<ItemOccurances> = Vec::new();

    let input = include_str!("input.txt");
    for line in input.lines() {
        let id = line.parse().unwrap();
        if let Some(item) = items.iter_mut().find(|item| item.id == id) {
            item.count += 1
        } else {
            items.push(ItemOccurances { id, count: 1 });
        };
    }

    items.sort_by_key(|item| item.count);

    let top_three = &items[&items.len() - 3..];
    let mut top_three_product: u64 = 1;
    for item in top_three {
        top_three_product *= item.id
    }

    let bottom_three = &items[..3];
    let mut bottom_three_product: u64 = 1;
    for item in bottom_three {
        bottom_three_product *= item.id
    }

    println!("Part 1: {}", top_three_product);
    println!("Part 2: {}", bottom_three_product);
}
