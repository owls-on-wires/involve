//! Shell-style patterns (`fnmatch`'s, as the format's first writer matched
//! them), what a scene's `acknowledged` entries are: `*` any run of
//! characters (`/` included), `?` any one, `[abc]` / `[a-z]` one of a set,
//! `[!abc]` one not in it; a `[` with no closing `]` is a literal `[`.
//! Case-sensitive, matched against the whole of `class:region`.

/// Whether `text` matches `pattern` (the whole of it).
#[must_use]
pub fn fnmatch(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    // iterative with one backtrack point per `*` (the last one seen): linear
    // in practice, never exponential
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    while ti < t.len() {
        if pi < p.len() {
            match p[pi] {
                '*' => {
                    star = Some((pi, ti));
                    pi += 1;
                    continue;
                }
                '?' => {
                    pi += 1;
                    ti += 1;
                    continue;
                }
                '[' => {
                    if let Some((ok, next)) = class(&p, pi, t[ti]) {
                        if ok {
                            pi = next;
                            ti += 1;
                            continue;
                        }
                    } else if t[ti] == '[' {
                        pi += 1;
                        ti += 1;
                        continue;
                    }
                }
                c => {
                    if c == t[ti] {
                        pi += 1;
                        ti += 1;
                        continue;
                    }
                }
            }
        }
        match star {
            Some((sp, st)) => {
                pi = sp + 1;
                ti = st + 1;
                star = Some((sp, st + 1));
            }
            None => return false,
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

/// A `[...]` set at `p[i]` against `c`: Some((matched, the index after
/// the `]`)), or None when the `[` has no `]` (then it is a literal).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the matcher (pattern, index, character, cursors as the formulas name them)"
)]
fn class(p: &[char], i: usize, c: char) -> Option<(bool, usize)> {
    let mut j = i + 1;
    let negate = j < p.len() && p[j] == '!';
    if negate {
        j += 1;
    }
    // a `]` first in the set is a member, as fnmatch reads it
    let start = j;
    let mut end = None;
    let mut k = j;
    while k < p.len() {
        if p[k] == ']' && k > start {
            end = Some(k);
            break;
        }
        k += 1;
    }
    let end = end?;
    let mut hit = false;
    let mut m = start;
    while m < end {
        if m + 2 < end && p[m + 1] == '-' {
            if p[m] <= c && c <= p[m + 2] {
                hit = true;
            }
            m += 3;
        } else {
            if p[m] == c {
                hit = true;
            }
            m += 1;
        }
    }
    Some((hit != negate, end + 1))
}

#[cfg(test)]
mod tests {
    use super::fnmatch;

    #[test]
    fn patterns_match_as_fnmatchcase() {
        assert!(fnmatch("*", ""));
        assert!(fnmatch("*", "cord_clearance:line_0/segment 2/B"));
        assert!(fnmatch(
            "cord_clearance:line_*/segment ?/B",
            "cord_clearance:line_0/segment 2/B"
        ));
        assert!(!fnmatch(
            "cord_clearance:line_*/segment ?/B",
            "cord_clearance:line_0/segment 12/B"
        ));
        assert!(fnmatch(
            "bend_radius:cord_[012]/node 4",
            "bend_radius:cord_1/node 4"
        ));
        assert!(!fnmatch(
            "bend_radius:cord_[!012]/node 4",
            "bend_radius:cord_1/node 4"
        ));
        assert!(fnmatch("x[a-c]y", "xby"));
        assert!(!fnmatch("x[a-c]y", "xdy"));
        assert!(fnmatch("a[b", "a[b"));
        assert!(fnmatch("*a*b*c", "xxaxxbxxc"));
        assert!(!fnmatch("*a*b*c", "xxaxxcxxb"));
        assert!(!fnmatch("Hub/cord_*/c8", "drum_capacity:cord_0/node 0"));
        assert!(!fnmatch("abc", "ABC"));
        assert!(fnmatch("[]]", "]"));
    }
}
