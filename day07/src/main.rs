use std::{collections::HashMap, fs};

type Equation<'a> = (HashMap<&'a str, f64>, f64, f64);

fn parse_equation(line: &str) -> Option<Equation<'_>> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        // "KEY is at X,Y" -> 1*KEY = (X, Y)
        [key, "is", "at", coords] => {
            let (x, y) = coords.split_once(',')?;
            Some((
                HashMap::from([(*key, 1.0)]),
                x.parse().ok()?,
                y.parse().ok()?,
            ))
        }
        // "M is between L and R" -> 2*M - L - R = (0, 0)
        [m, "is", "between", l, "and", r] => {
            let mut terms = HashMap::new();
            *terms.entry(*m).or_default() += 2.0;
            *terms.entry(*l).or_default() -= 1.0;
            *terms.entry(*r).or_default() -= 1.0;
            Some((terms, 0.0, 0.0))
        }
        // "A is +dx,+dy from B" -> A - B = (dx, dy)
        [a, "is", offset, "from", b] => {
            let (dx, dy) = offset.split_once(',')?;
            let mut terms = HashMap::new();
            *terms.entry(*a).or_default() += 1.0;
            *terms.entry(*b).or_default() -= 1.0;
            Some((terms, dx.parse().ok()?, dy.parse().ok()?))
        }
        _ => None,
    }
}

fn solve<'a>(mut eqs: Vec<Equation<'a>>, goal: &str) -> Option<(i32, i32)> {
    for i in 0..eqs.len() {
        // Pick a pivot variable (defer eliminating `goal` if another variable exists)
        let Some(&pivot) = eqs[i]
            .0
            .keys()
            .find(|&&k| k != goal)
            .or_else(|| eqs[i].0.keys().next())
        else {
            continue;
        };

        let scale = eqs[i].0[pivot];
        eqs[i].0.values_mut().for_each(|v| *v /= scale);
        eqs[i].1 /= scale;
        eqs[i].2 /= scale;

        let (p_terms, px, py) = (eqs[i].0.clone(), eqs[i].1, eqs[i].2);
        (0..eqs.len()).for_each(|j| {
            if i == j {
                return;
            }
            if let Some(&factor) = eqs[j].0.get(pivot) {
                for (&var, &coeff) in &p_terms {
                    let entry = eqs[j].0.entry(var).or_default();
                    *entry -= factor * coeff;
                    if entry.abs() < 1e-9 {
                        eqs[j].0.remove(var);
                    }
                }
                eqs[j].1 -= factor * px;
                eqs[j].2 -= factor * py;
            }
        });
    }

    eqs.into_iter().find_map(|(terms, x, y)| {
        (terms.len() == 1 && terms.contains_key(goal))
            .then_some((x.round() as i32, y.round() as i32))
    })
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    {
        let eqs = input.lines().filter_map(parse_equation).collect();
        println!("{:?}", solve(eqs, "SHOVEL"));
    }
    {
        let eqs = input.lines().filter_map(parse_equation).collect();
        println!("{:?}", solve(eqs, "X"));
    }
}
