//! Systematic Reed-Solomon recovery over GF(256), with polynomial 0x11d.
//! Shard positions identify equations. Missing shards use `None`.

type Matrix = Vec<Vec<u8>>;

fn mul(mut a: u8, mut b: u8) -> u8 {
    let mut product = 0;
    for _ in 0..8 {
        if b & 1 != 0 {
            product ^= a;
        }
        let high = a & 128 != 0;
        a <<= 1;
        if high {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    product
}

fn power(mut a: u8, mut exponent: usize) -> u8 {
    let mut result = 1;
    while exponent != 0 {
        if exponent & 1 != 0 {
            result = mul(result, a);
        }
        a = mul(a, a);
        exponent >>= 1;
    }
    result
}

fn invert(mut a: Matrix) -> Option<Matrix> {
    let n = a.len();
    let mut inverse = vec![vec![0; n]; n];
    for (i, row) in inverse.iter_mut().enumerate() {
        row[i] = 1;
    }
    for col in 0..n {
        let pivot = (col..n).find(|&row| a[row][col] != 0)?;
        a.swap(col, pivot);
        inverse.swap(col, pivot);
        let scale = power(a[col][col], 254);
        for j in 0..n {
            a[col][j] = mul(a[col][j], scale);
            inverse[col][j] = mul(inverse[col][j], scale);
        }
        for row in 0..n {
            if row == col {
                continue;
            }
            let scale = a[row][col];
            for j in 0..n {
                a[row][j] ^= mul(scale, a[col][j]);
                inverse[row][j] ^= mul(scale, inverse[col][j]);
            }
        }
    }
    Some(inverse)
}

/// A fixed matrix application. Lookup tables belong to the plan.
pub struct Plan {
    matrix: Matrix,
    tables: Option<Vec<Vec<[u8; 256]>>>,
}

impl Plan {
    fn new(matrix: Matrix, lookup: bool) -> Self {
        let tables = lookup.then(|| {
            matrix
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|&c| {
                            let mut values = [0; 256];
                            for (i, value) in (0u8..=255).zip(values.iter_mut()) {
                                *value = mul(c, i);
                            }
                            values
                        })
                        .collect()
                })
                .collect()
        });
        Self { matrix, tables }
    }

    /// Return one output shard per matrix row. Reject unequal or wrong input counts.
    #[must_use]
    pub fn apply(&self, data: &[Vec<u8>]) -> Option<Vec<Vec<u8>>> {
        let length = data.first()?.len();
        if data.len() != self.matrix.first()?.len() || data.iter().any(|s| s.len() != length) {
            return None;
        }
        let mut result = vec![vec![0; length]; self.matrix.len()];
        for (row, output) in result.iter_mut().enumerate() {
            for (col, input) in data.iter().enumerate() {
                let coefficient = self.matrix[row][col];
                if let Some(tables) = &self.tables {
                    for (out, &value) in output.iter_mut().zip(input) {
                        *out ^= tables[row][col][usize::from(value)];
                    }
                } else {
                    for (out, &value) in output.iter_mut().zip(input) {
                        *out ^= mul(coefficient, value);
                    }
                }
            }
        }
        Some(result)
    }
}

/// A systematic evaluation code with k data and r repair shards.
pub struct Codec {
    k: usize,
    generator: Matrix,
}

impl Codec {
    /// Build for k >= 1, r >= 1 and k + r <= 255. Return None outside this domain.
    #[must_use]
    pub fn new(k: usize, r: usize) -> Option<Self> {
        let n = k.checked_add(r)?;
        if k == 0 || r == 0 || n > 255 {
            return None;
        }
        let vandermonde: Matrix = (0u8..=254)
            .take(n)
            .map(|x| (0..k).map(|e| power(x, e)).collect())
            .collect();
        let inverse = invert(vandermonde[..k].to_vec())?;
        let generator = vandermonde
            .iter()
            .map(|row| {
                (0..k)
                    .map(|col| {
                        row.iter()
                            .enumerate()
                            .fold(0, |sum, (j, &v)| sum ^ mul(v, inverse[j][col]))
                    })
                    .collect()
            })
            .collect();
        Some(Self { k, generator })
    }

    /// Prepare repair equations. Lookup mode builds k*r tables of 256 bytes.
    #[must_use]
    pub fn parity_plan(&self, lookup: bool) -> Plan {
        Plan::new(self.generator[self.k..].to_vec(), lookup)
    }

    /// Return data unchanged followed by repairs. Reject malformed shard lengths.
    #[must_use]
    pub fn encode(&self, data: &[Vec<u8>], lookup: bool) -> Option<Vec<Vec<u8>>> {
        let mut output = data.to_vec();
        output.extend(self.parity_plan(lookup).apply(data)?);
        Some(output)
    }

    /// Recover all original data from the first k available equations.
    /// Reject insufficient survivors, wrong counts and unequal available lengths.
    /// Callers must validate integrity and shard identity before marking one available.
    #[must_use]
    pub fn recover(&self, shards: &[Option<Vec<u8>>], lookup: bool) -> Option<Vec<Vec<u8>>> {
        if shards.len() != self.generator.len() {
            return None;
        }
        let selected: Vec<_> = shards
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|s| (i, s)))
            .collect();
        let length = selected.first()?.1.len();
        if selected.len() < self.k || selected.iter().any(|(_, s)| s.len() != length) {
            return None;
        }
        let rows = selected[..self.k]
            .iter()
            .map(|(i, _)| self.generator[*i].clone())
            .collect();
        let inverse = invert(rows)?;
        let inputs: Vec<_> = selected[..self.k]
            .iter()
            .map(|(_, s)| (*s).clone())
            .collect();
        Plan::new(inverse, lookup).apply(&inputs)
    }
}

/// One repair shard for a single-erasure contract. Empty shards are valid.
#[must_use]
pub fn xor_parity(data: &[Vec<u8>]) -> Option<Vec<u8>> {
    let length = data.first()?.len();
    if data.iter().any(|s| s.len() != length) {
        return None;
    }
    let mut parity = vec![0; length];
    for shard in data {
        for (out, &value) in parity.iter_mut().zip(shard) {
            *out ^= value;
        }
    }
    Some(parity)
}

/// Rebuild at most one absent shard, returning all k+1 data and parity shards.
#[must_use]
pub fn xor_recover(shards: &[Option<Vec<u8>>]) -> Option<Vec<Vec<u8>>> {
    if shards.len() < 2 || shards.iter().filter(|s| s.is_none()).count() > 1 {
        return None;
    }
    let present: Vec<_> = shards.iter().filter_map(Clone::clone).collect();
    let missing = xor_parity(&present)?;
    Some(
        shards
            .iter()
            .map(|s| s.as_ref().unwrap_or(&missing).clone())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_field_products() {
        for a in 0u8..=255 {
            for b in 0u8..=255 {
                let mut polynomial = 0u16;
                for bit in 0..8 {
                    if b & (1 << bit) != 0 {
                        polynomial ^= u16::from(a) << bit;
                    }
                }
                for degree in (8..16).rev() {
                    if polynomial & (1 << degree) != 0 {
                        polynomial ^= 0x11d << (degree - 8);
                    }
                }
                assert_eq!(u16::from(mul(a, b)), polynomial);
            }
        }
    }
    #[test]
    fn matrix_edges() {
        assert!(invert(vec![vec![1, 1], vec![1, 1]]).is_none());
        assert!(Codec::new(0, 2).is_none());
        assert!(Codec::new(255, 1).is_none());
        let codec = Codec::new(3, 2).unwrap();
        let data = vec![vec![5], vec![7], vec![9]];
        let encoded = codec.encode(&data, false).unwrap();
        assert_eq!(encoded, vec![vec![5], vec![7], vec![9], vec![11], vec![61]]);
        let damaged = vec![None, Some(vec![7]), None, Some(vec![11]), Some(vec![61])];
        assert_eq!(codec.recover(&damaged, true).unwrap(), data);
    }
}
