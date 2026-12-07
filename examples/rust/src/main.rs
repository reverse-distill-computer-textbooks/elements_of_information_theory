//! Educational Huffman code, not a serialized production format.
use std::collections::HashMap;
type Node = (u32, usize, Vec<(usize, String)>);

fn build(weights: &[u32]) -> Vec<String> {
    assert!(weights.len() >= 2 && weights.iter().all(|&w| w > 0));
    let mut queue: Vec<Node> = weights.iter().enumerate()
        .map(|(i,&w)| (w,i,vec![(i,String::new())])).collect();
    let mut serial = weights.len();
    while queue.len() > 1 {
        queue.sort_by_key(|n| (n.0,n.1));
        let (a,_,left) = queue.remove(0);
        let (b,_,right) = queue.remove(0);
        let words = left.into_iter().map(|(i,s)| (i,format!("0{s}")))
            .chain(right.into_iter().map(|(i,s)| (i,format!("1{s}")))).collect();
        queue.push((a+b,serial,words));
        serial += 1;
    }
    let mut result = vec![String::new();weights.len()];
    for (i,word) in queue.pop().unwrap().2 {
        result[i] = word;
    }
    result
}

fn decode(bits: &str, words: &[String]) -> Option<Vec<usize>> {
    let (mut pending,mut out) = (String::new(),Vec::new());
    for b in bits.chars() {
        pending.push(b);
        if let Some(i) = words.iter().position(|word| word == &pending) {
            out.push(i);
            pending.clear();
        }
    }
    pending.is_empty().then_some(out)
}

fn optimum(mut w: Vec<u32>, memo: &mut HashMap<Vec<u32>,u32>) -> u32 {
    if w.len() == 1 { return 0; }
    w.sort_unstable();
    if let Some(&answer) = memo.get(&w) { return answer; }
    let mut best = u32::MAX;
    for i in 0..w.len() {
        for j in i+1..w.len() {
            let merged = w[i]+w[j];
            let mut rest: Vec<_> = w.iter().enumerate()
                .filter_map(|(k,&x)| (k!=i && k!=j).then_some(x)).collect();
            rest.push(merged);
            best = best.min(merged+optimum(rest,memo));
        }
    }
    memo.insert(w,best);
    best
}

fn verify() {
    let mut memo = HashMap::new();
    let mut checked = 0;
    for n in 2..=5 {
        for mut k in 0..4usize.pow(n) {
            let w: Vec<u32> = (0..n).map(|_| {
                let weight = (1+k%4) as u32;
                k /= 4;
                weight
            }).collect();
            let words = build(&w);
            for (i,a) in words.iter().enumerate() {
                assert!(!words.iter().enumerate().any(|(j,b)| i!=j && b.starts_with(a)));
            }
            let cost: u32 = w.iter().zip(&words).map(|(w,b)| w*b.len() as u32).sum();
            assert_eq!(cost,optimum(w.clone(),&mut memo));
            let total = f64::from(w.iter().sum::<u32>());
            let entropy: f64 = w.iter().map(|&w| {
                let p = f64::from(w)/total;
                -p*p.log2()
            }).sum();
            let average = f64::from(cost)/total;
            assert!(entropy-1e-12 <= average && average < entropy+1.0);
            let message: Vec<_> = (0..w.len()).chain([0,0,w.len()-1]).collect();
            assert_eq!(decode(&message.iter().map(|&i| words[i].as_str()).collect::<String>(),&words),
                       Some(message));
            checked += 1;
        }
    }
    assert_eq!(checked,1360);
    assert_eq!(build(&[1,1,1,1]), ["00","01","10","11"]);
    assert_eq!(decode("0", &build(&[1,1,1,1])), None);
    println!("{checked} frequency vectors; optimum, prefix property, entropy bound and round trip verified");
}
fn main() { verify(); }
#[test]
fn exhaustive_vectors() { verify(); }
