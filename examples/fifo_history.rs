//! Bounded DFS checks small complete histories against a sequential FIFO.
use std::collections::{HashSet, VecDeque};
#[derive(Clone, Copy)]
enum Op { Push(i32), Pop(Option<i32>) }
type Call = (usize, usize, Op);

fn witness(h: &[Call]) -> Option<Vec<usize>> {
    assert!(h.len() < usize::BITS as usize);
    let mut events = HashSet::new();
    assert!(h.iter().all(|&(a,b,_)| a < b && events.insert(a) && events.insert(b)));
    let before: Vec<usize> = h.iter().map(|&(a,_,_)| {
        h.iter().enumerate().filter(|(_, (_,b,_))| *b < a)
            .fold(0, |bits, (i, _)| bits | 1 << i)
    }).collect();
    type Seen = HashSet<(usize, VecDeque<i32>)>;
    fn visit(h: &[Call], before: &[usize], used: usize, state: VecDeque<i32>,
             path: &mut Vec<usize>, failed: &mut Seen) -> bool {
        if path.len() == h.len() { return true; }
        let key = (used, state.clone());
        if failed.contains(&key) { return false; }
        for (i, &(_,_,op)) in h.iter().enumerate() {
            if (used & (1 << i)) != 0 || (before[i] & !used) != 0 { continue; }
            let mut next = state.clone();
            match op {
                Op::Push(v) => next.push_back(v),
                Op::Pop(v) if next.pop_front() == v => (),
                Op::Pop(_) => continue,
            }
            path.push(i);
            if visit(h, before, used | 1 << i, next, path, failed) { return true; }
            path.pop();
        }
        failed.insert(key);
        false
    }
    let mut path = Vec::new();
    visit(h, &before, 0, VecDeque::new(), &mut path, &mut HashSet::new()).then_some(path)
}

fn permutations<F: FnMut(&[usize])>(a: &mut [usize], i: usize, f: &mut F) {
    if i == a.len() { f(a); return; }
    for j in i..a.len() {
        a.swap(i, j);
        permutations(a, i+1, f);
        a.swap(i, j);
    }
}
fn reference(h: &[Call]) -> bool {
    let mut indices = (0..h.len()).collect::<Vec<_>>();
    let mut ok = false;
    permutations(&mut indices, 0, &mut |p| {
        if p.iter().enumerate().any(|(k,&i)| p[k+1..].iter().any(|&j| h[j].1 < h[i].0)) {
            return;
        }
        let mut values = Vec::new();
        for &i in p {
            match h[i].2 {
                Op::Push(x) => values.push(x),
                Op::Pop(v) => {
                    let observed = if values.is_empty() { None } else { Some(values.remove(0)) };
                    if observed != v { return; }
                }
            }
        }
        ok = true;
    });
    ok
}
fn main() {
    use Op::{Pop, Push};
    assert_eq!(witness(&[(0,4,Push(9)), (1,2,Pop(None))]), Some(vec![1,0]));
    assert_eq!(witness(&[(0,1,Push(9)), (2,3,Pop(None))]), None);
    let ops = [Push(1), Push(2), Pop(None), Pop(Some(1)), Pop(Some(2))];
    let mut count = 0;
    permutations(&mut [0,1,2,3,4,5], 0, &mut |p| {
        if (0..3).any(|i| p[2*i] > p[2*i+1]) { return; }
        for a in ops { for b in ops { for c in ops {
            let h = [(p[0],p[1],a), (p[2],p[3],b), (p[4],p[5],c)];
            assert_eq!(witness(&h).is_some(), reference(&h));
            count += 1;
        }}}
    });
    println!("{count} complete histories checked against a permutation oracle");
}
