// TODO: Given a vector of integers, split it in two halves
//  and compute the sum of each half in a separate thread.
//  Don't perform any heap allocation. Don't leak any memory.
use std::thread;
use std::thread::scope;

pub fn sum(v: Vec<i32>) -> i32 {
    let mid = v.len() / 2;

    scope(|s| {
        let left = s.spawn( || v[..mid].iter().sum::<i32>());
        let right = s.spawn( || v[mid..].iter().sum::<i32>());
        left.join().unwrap() + right.join().unwrap()
    })
}
