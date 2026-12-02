use std::fmt::Display;
use std::{
    collections::{HashSet, LinkedList},
    isize,
};
aoc_rust::solution!(2026, 1);

#[derive(Debug)]
struct Entry {
    pub id: String,
    pub count: isize,
}

fn part_one(input: &str) -> Option<impl Display> {
    //Input is a List of different IDs, separated by a new line
    //Task: find the three most present IDs and multiply them together

    let ids = input.split('\n');

    let mut id_list = LinkedList::<Entry>::new();
    let mut seen_ids = HashSet::<String>::new();

    //Counting the occurrences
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

    //Sorting the List
    let mut id_vec: Vec<&Entry> = id_list.iter().collect();
    id_vec.sort_by(|a, b| (&a.count).cmp(&b.count));
    id_vec.reverse();

    let mut sorted_list: LinkedList<&&Entry> = id_vec.iter().collect();

    //Finding the top and bot 3 and multiplying them together
    let mut val_most = 1;
    for _i in 1..4 {
        let front = sorted_list.pop_front();
        let s_front = match front {
            Some(s) => s.id.parse::<isize>(),
            None => Ok(1),
        };
        let val_front = match s_front {
            Ok(n) => n,
            Err(e) => 1,
        };
        val_most *= val_front;
    }
    Some(val_most)
}

fn part_two(input: &str) -> Option<impl Display> {
    //Input is a List of different IDs, separated by a new line
    //Task: find the three most present IDs and multiply them together

    let ids = input.split('\n');

    let mut id_list = LinkedList::<Entry>::new();
    let mut seen_ids = HashSet::<String>::new();

    //Counting the occurrences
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

    //Sorting the List
    let mut id_vec: Vec<&Entry> = id_list.iter().collect();
    id_vec.sort_by(|a, b| (&a.count).cmp(&b.count));
    id_vec.reverse();

    let mut sorted_list: LinkedList<&&Entry> = id_vec.iter().collect();

    //Finding the top and bot 3 and multiplying them together
    let mut val_least = 1;

    for _i in 1..4 {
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
    Some(val_least)
}
