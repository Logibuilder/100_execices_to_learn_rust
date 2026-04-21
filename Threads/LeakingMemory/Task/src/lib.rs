// TODO: Given a vector of integers, leak its heap allocation.
//  Then split the resulting static slice into two halves and
//  sum each half in a separate thread.
//  Hint: check out `Vec::leak`.

use std::thread;

pub fn sum(v: Vec<i32>) -> i32 {
    let slice : &'static  [i32] = v.leak();
    let mid= slice.len() / 2;
    let (left, right) = slice.split_at(mid);
    let handle_right = thread::spawn(move || right.iter().sum::<i32>());
    let handle_left = thread::spawn(move || left.iter().sum::<i32>());
    handle_right.join().unwrap() + handle_left.join().unwrap()
}
