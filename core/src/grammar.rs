//! A grammar of design: families of moves, one of which is picked from each.
//! Every combination has a number, so a design can be named, varied, and
//! crossed with another. Bridges, arcologies and space habitats share it.

use crate::math::*;
use crate::model::Model;

/// A move: its word, its name, and how much it draws the eye.
pub type Move = (&'static str, &'static str, u8);

pub struct Grammar {
    pub id: &'static str,
    pub name: &'static str,
    pub families: &'static [(&'static str, &'static [Move])],
}

pub type Lock = Vec<Option<usize>>;

impl Grammar {
    /// How many designs there are, before a seed varies their proportions.
    pub fn count(&self) -> u64 {
        let mut n = 1;
        for f in self.families.iter() {
            n *= f.1.len() as u64;
        }
        n
    }
    pub fn moves(&self) -> usize {
        let mut n = 0;
        for f in self.families.iter() {
            n += f.1.len();
        }
        n
    }
    /// The number of a design, from 1.
    pub fn number(&self, p: &Vec<usize>) -> u64 {
        let mut n = 0;
        for (f, x) in self.families.iter().zip(p.iter()) {
            n = n * f.1.len() as u64 + *x as u64;
        }
        n + 1
    }
    /// The design with a number. Numbers past the last start again.
    pub fn from_number(&self, n: u64) -> Vec<usize> {
        let mut n = (if n > 0 { n - 1 } else { 0 }) % self.count();
        let mut p = vec![0; self.families.len()];
        for i in 0..p.len() {
            let f = p.len() - 1 - i;
            let k = self.families[f].1.len() as u64;
            p[f] = (n % k) as usize;
            n /= k;
        }
        p
    }
    /// The family and place of a word.
    pub fn find(&self, word: &str) -> Option<(usize, usize)> {
        for f in 0..self.families.len() {
            for i in 0..self.families[f].1.len() {
                if self.families[f].1[i].0 == word {
                    return Some((f, i));
                }
            }
        }
        None
    }
    /// Reads words and a design number, split by commas. Later words win.
    pub fn read(&self, text: &str) -> Lock {
        let mut l: Lock = vec![None; self.families.len()];
        for word in text.split(',') {
            let word = word.trim();
            if let Ok(n) = word.parse::<u64>() {
                for (f, x) in self.from_number(n).iter().enumerate() {
                    l[f] = Some(*x);
                }
            } else if let Some((f, i)) = self.find(word) {
                l[f] = Some(i);
            }
        }
        l
    }
    /// The best of a few draws. `fit` scores how well the parts agree.
    pub fn design(&self, l: &Lock, fit: &dyn Fn(&Vec<usize>) -> f64, rng: &mut Rng) -> Vec<usize> {
        let mut best = Vec::new();
        let mut top = -1.0e9;
        for _ in 0..24 {
            let mut p = Vec::new();
            let mut loud = 0;
            for f in 0..self.families.len() {
                let any = rng.below(self.families[f].1.len());
                let x = l[f].unwrap_or(any);
                loud += self.families[f].1[x].2 as i32;
                p.push(x);
            }
            // One or two loud moves make a design; five make a noise.
            let over = loud as f64 - 5.0;
            let s = fit(&p) - 0.35 * over * over + rng.range(0.0, 2.0);
            if s > top {
                top = s;
                best = p;
            }
        }
        best
    }
    pub fn describe(&self, m: &mut Model, p: &Vec<usize>) {
        for (f, x) in self.families.iter().zip(p.iter()) {
            m.fact(f.0, f.1[*x].1.to_string());
        }
        m.fact("Design number", format!("{} of {}", self.number(p), self.count()));
    }
}
