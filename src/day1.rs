use std::{
    collections::{HashSet, LinkedList},
    isize,
};

#[derive(Debug)]
struct Entry {
    pub id: String,
    pub count: isize,
}

pub fn solve(input: String) {
    //Input is a List of different IDs, separated by a new line
    //Task: find the three most present IDs and multiply them together

    let ids = input.split('\n');

    let mut id_list = LinkedList::<Entry>::new();
    let mut seen_ids = HashSet::<String>::new();

    for id in ids {
        let id = id.trim();
        if id == "" {
            continue;
        }
        //If not seen yet add the entry to the back of the list
        if !seen_ids.contains(id) {
            let new_entry = Entry {
                id: id.to_string(),
                count: 1,
            };
            seen_ids.insert(id.to_string());
            id_list.push_back(new_entry);

            continue;
        }

        for entry in id_list.iter_mut() {
            if entry.id == id {
                let new_entry = Entry {
                    id: id.to_string(),
                    count: entry.count + 1,
                };

                *entry = new_entry;
            }
        }
    }

    let mut id_vec: Vec<&Entry> = id_list.iter().collect();
    id_vec.sort_by(|a, b| (&a.count).cmp(&b.count));
    //id_vec.reverse();

    let mut sorted_list: LinkedList<&&Entry> = id_vec.iter().collect();

    let mut val_most = 1;
    let mut val_least = 1;

    for i in 1..4 {
        println!("Next number: {}", i);
        let front = sorted_list.pop_front();
        let s_front = match front {
            Some(s) => {
                println!("{:#?}", s);
                s.id.parse::<isize>()
            }
            None => Ok(1),
        };
        let val_front = match s_front {
            Ok(n) => {
                println!("{}", n);
                n
            }
            Err(e) => {
                println!("Error: {}", e);
                1
            }
        };
        val_most *= val_front;

        let back = sorted_list.pop_back();
        let s_back = match back {
            Some(s) => s.id.parse::<isize>(),
            None => Ok(1),
        };
        let val_back = match s_back {
            Ok(n) => n,
            Err(_) => 1,
        };
        val_least *= val_back;
    }

    println!("Part1: {}, and Part2: {}", val_most, val_least);
}

pub fn solve_worse(input: String) {
    //Input is a List of different IDs, separated by a new line
    //Task: find the three most present IDs and multiply them together

    let ids = input.split('\n');

    let mut id_list = LinkedList::<Entry>::new();
    let mut seen_ids = HashSet::<String>::new();

    for id in ids {
        //If not seen yet add the entry to the back of the list
        if !seen_ids.contains(id) {
            let new_entry = Entry {
                id: id.to_string(),
                count: 1,
            };
            seen_ids.insert(id.to_string());
            id_list.push_back(new_entry);

            continue;
        }

        for entry in id_list.iter_mut() {
            if entry.id == id {
                let new_entry = Entry {
                    id: id.to_string(),
                    count: entry.count + 1,
                };

                *entry = new_entry;
            }
        }
    }
    //Finding the top three

    let mut top1: Entry = Entry {
        id: "".to_string(),
        count: 0,
    };
    let mut top2: Entry = Entry {
        id: "".to_string(),
        count: 0,
    };
    let mut top3: Entry = Entry {
        id: "".to_string(),
        count: 0,
    };

    //Part 2 three least common:
    //
    let mut bot1: Entry = Entry {
        id: "".to_string(),
        count: 2000,
    };
    let mut bot2: Entry = Entry {
        id: "".to_string(),
        count: 2000,
    };
    let mut bot3: Entry = Entry {
        id: "".to_string(),
        count: 2000,
    };

    for entry in id_list {
        println!("{:#?}", entry);
        if entry.count > top1.count {
            top3 = top2;
            top2 = top1;
            top1 = entry;
            continue;
        }
        if entry.count > top2.count {
            top3 = top2;
            top2 = entry;
            continue;
        }
        if entry.count > top3.count {
            top3 = entry;
            continue;
        }

        if entry.count < bot1.count {
            bot3 = bot2;
            bot2 = bot1;
            bot1 = entry;
            continue;
        }
        if entry.count < bot2.count {
            bot3 = bot2;
            bot2 = entry;
            continue;
        }
        if entry.count > bot3.count {
            bot3 = entry;
            continue;
        }
    }

    //Final Results:
    println!("Final result:");
    println!("Most: {:?}", top1);
    println!("Second: {:?}", top2);
    println!("Third: {:?}", top3);

    //Final Results :
    println!("Final result (Least):");
    println!("LEast: {:?}", bot1);
    println!("Second: {:?}", bot2);
    println!("Third: {:?}", bot3);

    //Should be 45_307_368
}
