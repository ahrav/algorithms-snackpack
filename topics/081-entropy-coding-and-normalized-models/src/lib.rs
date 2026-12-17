//! Four-symbol entropy coding with explicit model and output bounds.
#![forbid(unsafe_code)]
// All fallible integer conversions below follow checked block or model bounds.
#![allow(clippy::many_single_char_names, clippy::missing_panics_doc)]

/// Largest accepted decoded block, in symbols.
pub const MAX_SYMBOLS: usize = 1 << 20;
const TOTAL: u64 = 256;
const LOWER: u64 = 1 << 23;
const HALF: u64 = 1 << 31;
const QUARTER: u64 = 1 << 30;
const TOP: u64 = (1 << 32) - 1;

/// Frame methods. These educational formats are specific to this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    /// One byte per symbol, with a five-byte header.
    Raw,
    /// Fixed two-bit symbols with a five-byte header.
    Packed,
    /// Canonical Huffman codes derived from the serialized model.
    Huffman,
    /// Arithmetic range coding with bitwise interval renormalization.
    Range,
    /// Bytewise range asymmetric numeral systems.
    Rans,
}

impl Codec {
    fn tag(self) -> u8 {
        match self {
            Self::Raw => 0,
            Self::Packed => 4,
            Self::Huffman => 1,
            Self::Range => 2,
            Self::Rans => 3,
        }
    }
}

/// Exact public failure classes. Output remains local until decode succeeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A source or raw-frame symbol exceeds three.
    Symbol,
    /// A caller or format bound would be exceeded.
    Limit,
    /// A frequency is zero or the frequency sum differs from 256.
    Model,
    /// A tag, bit boundary, state, or completion check failed.
    Format,
    /// A required header, payload byte, or bit is absent.
    Truncated,
}

/// Build positive integer frequencies summing to 256.
///
/// Ties go to the smallest symbol. Empty input receives the uniform model.
///
/// # Errors
/// Returns [`Error::Limit`] for more than [`MAX_SYMBOLS`] symbols and
/// [`Error::Symbol`] for symbols outside `0..4`.
pub fn normalize(input: &[u8]) -> Result<[u16; 4], Error> {
    if input.len() > MAX_SYMBOLS {
        return Err(Error::Limit);
    }
    let mut counts = [0i64; 4];
    for &s in input {
        *counts.get_mut(usize::from(s)).ok_or(Error::Symbol)? += 1;
    }
    if input.is_empty() {
        return Ok([64; 4]);
    }
    let n = i64::try_from(input.len()).map_err(|_| Error::Limit)?;
    let mut f = counts.map(|v| (v * 256 / n).max(1));
    while f.iter().sum::<i64>() != 256 {
        let add = f.iter().sum::<i64>() < 256;
        let s = (0..4)
            .filter(|&i| add || f[i] > 1)
            .max_by_key(|&i| {
                let deficit = counts[i] * 256 - f[i] * n;
                (if add { deficit } else { -deficit }, 4 - i)
            })
            .ok_or(Error::Model)?;
        f[s] += if add { 1 } else { -1 };
    }
    Ok(f.map(|v| u16::try_from(v).expect("positive frequency at most 253")))
}

fn cumulative(f: [u16; 4]) -> Result<[u64; 5], Error> {
    if f.contains(&0) || f.iter().map(|&v| u64::from(v)).sum::<u64>() != TOTAL {
        return Err(Error::Model);
    }
    let mut c = [0; 5];
    for i in 0..4 {
        c[i + 1] = c[i] + u64::from(f[i]);
    }
    Ok(c)
}

/// Derive `(code, length)` in increasing length, then symbol order.
///
/// # Errors
/// Returns [`Error::Model`] for an invalid frequency model.
pub fn canonical(f: [u16; 4]) -> Result<[(u8, u8); 4], Error> {
    cumulative(f)?;
    let mut nodes: Vec<(u16, usize, u8)> = (0..4).map(|i| (f[i], i, 1 << i)).collect();
    let mut lengths = [0u8; 4];
    while nodes.len() > 1 {
        nodes.sort_unstable_by_key(|&(weight, first, _)| (weight, first));
        let a = nodes.remove(0);
        let b = nodes.remove(0);
        let mask = a.2 | b.2;
        for (i, len) in lengths.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                *len += 1;
            }
        }
        nodes.push((a.0 + b.0, a.1.min(b.1), mask));
    }
    let mut order: Vec<_> = (0..4).collect();
    order.sort_unstable_by_key(|&i| (lengths[i], i));
    let (mut code, mut previous) = (0u8, 0u8);
    let mut result = [(0, 0); 4];
    for s in order {
        code <<= lengths[s] - previous;
        result[s] = (code, lengths[s]);
        code += 1;
        previous = lengths[s];
    }
    Ok(result)
}

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    len: usize,
}

impl Bits {
    fn push(&mut self, bit: bool) {
        if self.len.is_multiple_of(8) {
            self.bytes.push(0);
        }
        if bit {
            let last = self.bytes.len() - 1;
            self.bytes[last] |= 1 << (7 - self.len % 8);
        }
        self.len += 1;
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    len: usize,
    pos: usize,
}

impl Reader<'_> {
    fn bit(&mut self) -> Result<u64, Error> {
        if self.pos >= self.len {
            return Err(Error::Truncated);
        }
        let b = (self.bytes[self.pos / 8] >> (7 - self.pos % 8)) & 1;
        self.pos += 1;
        Ok(u64::from(b))
    }
}

fn emit(bits: &mut Bits, bit: bool, pending: &mut usize) {
    bits.push(bit);
    for _ in 0..*pending {
        bits.push(!bit);
    }
    *pending = 0;
}

fn range_encode(input: &[u8], c: [u64; 5]) -> Bits {
    let (mut low, mut high, mut pending) = (0u64, TOP, 0);
    let mut bits = Bits::default();
    for &s in input {
        let s = usize::from(s);
        let width = high - low + 1;
        high = low + width * c[s + 1] / TOTAL - 1;
        low += width * c[s] / TOTAL;
        loop {
            if high < HALF {
                emit(&mut bits, false, &mut pending);
            } else if low >= HALF {
                emit(&mut bits, true, &mut pending);
                low -= HALF;
                high -= HALF;
            } else if low >= QUARTER && high < 3 * QUARTER {
                pending += 1;
                low -= QUARTER;
                high -= QUARTER;
            } else {
                break;
            }
            low *= 2;
            high = high * 2 + 1;
        }
    }
    pending += 1;
    emit(&mut bits, low >= QUARTER, &mut pending);
    for _ in 0..32 {
        bits.push(false);
    }
    bits
}

fn rans_encode(input: &[u8], f: [u16; 4], c: [u64; 5]) -> Bits {
    let mut x = LOWER;
    let mut emitted = Vec::new();
    for &s in input.iter().rev() {
        let s = usize::from(s);
        let freq = u64::from(f[s]);
        while x >= LOWER * freq {
            emitted.push(u8::try_from(x & 255).expect("low byte"));
            x >>= 8;
        }
        x = (x / freq) * TOTAL + x % freq + c[s];
    }
    let mut bytes = u32::try_from(x)
        .expect("normalized state below 2^31")
        .to_le_bytes()
        .to_vec();
    bytes.extend(emitted.into_iter().rev());
    Bits {
        len: bytes.len() * 8,
        bytes,
    }
}

/// Encode one bounded, independently modeled block.
///
/// `stale` selects the fixed A-heavy model `[253,1,1,1]`. Otherwise the current
/// block supplies its own model. Raw encoding validates symbols directly.
/// Coded frames carry all four frequencies, including for Huffman.
///
/// # Errors
/// Returns [`Error::Symbol`] or [`Error::Limit`] for an invalid source block.
pub fn encode(input: &[u8], codec: Codec, stale: bool) -> Result<Vec<u8>, Error> {
    if input.len() > MAX_SYMBOLS {
        return Err(Error::Limit);
    }
    if input.iter().any(|&s| s > 3) {
        return Err(Error::Symbol);
    }
    let mut frame = vec![codec.tag()];
    frame.extend(
        u32::try_from(input.len())
            .map_err(|_| Error::Limit)?
            .to_le_bytes(),
    );
    if codec == Codec::Raw {
        frame.extend(input);
        return Ok(frame);
    }
    if codec == Codec::Packed {
        let mut bits = Bits::default();
        for &s in input {
            bits.push(s & 2 != 0);
            bits.push(s & 1 != 0);
        }
        frame.extend(bits.bytes);
        return Ok(frame);
    }
    let f = if stale {
        [253, 1, 1, 1]
    } else {
        normalize(input)?
    };
    let c = cumulative(f)?;
    let bits = match codec {
        Codec::Raw | Codec::Packed => unreachable!(),
        Codec::Huffman => {
            let prefixes = canonical(f)?;
            let mut bits = Bits::default();
            for &s in input {
                let (code, len) = prefixes[usize::from(s)];
                for shift in (0..len).rev() {
                    bits.push((code >> shift) & 1 != 0);
                }
            }
            bits
        }
        Codec::Range => range_encode(input, c),
        Codec::Rans => rans_encode(input, f, c),
    };
    for v in f {
        frame.extend(v.to_le_bytes());
    }
    frame.extend(
        u32::try_from(bits.len)
            .map_err(|_| Error::Limit)?
            .to_le_bytes(),
    );
    frame.extend(bits.bytes);
    Ok(frame)
}

fn read_u32(frame: &[u8], offset: usize) -> Result<u32, Error> {
    let b = frame.get(offset..offset + 4).ok_or(Error::Truncated)?;
    Ok(u32::from_le_bytes(
        b.try_into().map_err(|_| Error::Truncated)?,
    ))
}

fn range_decode(n: usize, c: [u64; 5], bits: &mut Reader<'_>) -> Result<Vec<u8>, Error> {
    let (mut low, mut high, mut code) = (0u64, TOP, 0u64);
    for _ in 0..32 {
        code = code * 2 + bits.bit()?;
    }
    let mut output = Vec::with_capacity(n);
    for _ in 0..n {
        if code < low || code > high {
            return Err(Error::Format);
        }
        let width = high - low + 1;
        let slot = ((code - low + 1) * TOTAL - 1) / width;
        let s = (0..4).find(|&s| slot < c[s + 1]).ok_or(Error::Format)?;
        output.push(u8::try_from(s).expect("four-symbol alphabet"));
        high = low + width * c[s + 1] / TOTAL - 1;
        low += width * c[s] / TOTAL;
        loop {
            if high < HALF {
                // The interval already lies in the lower half.
            } else if low >= HALF {
                low -= HALF;
                high -= HALF;
                code -= HALF;
            } else if low >= QUARTER && high < 3 * QUARTER {
                low -= QUARTER;
                high -= QUARTER;
                code -= QUARTER;
            } else {
                break;
            }
            low *= 2;
            high = high * 2 + 1;
            code = code * 2 + bits.bit()?;
        }
    }
    // Finalization leaves two guard bits after decoder lookahead.
    if bits.len - bits.pos != 2 {
        return Err(Error::Format);
    }
    while bits.pos < bits.len {
        if bits.bit()? != 0 {
            return Err(Error::Format);
        }
    }
    Ok(output)
}

fn rans_decode(n: usize, f: [u16; 4], c: [u64; 5], payload: &[u8]) -> Result<Vec<u8>, Error> {
    let mut x = u64::from(read_u32(payload, 0)?);
    if !(LOWER..LOWER * 256).contains(&x) {
        return Err(Error::Format);
    }
    let mut table = [0u8; 256];
    for (s, pair) in c.windows(2).enumerate() {
        for slot in pair[0]..pair[1] {
            table[usize::try_from(slot).expect("model total 256")] =
                u8::try_from(s).expect("symbol");
        }
    }
    let mut pos = 4;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let slot = usize::try_from(x & 255).expect("low byte");
        let s = usize::from(table[slot]);
        out.push(table[slot]);
        x = u64::from(f[s]) * (x >> 8) + u64::try_from(slot).expect("slot") - c[s];
        while x < LOWER {
            x = x * 256 + u64::from(*payload.get(pos).ok_or(Error::Truncated)?);
            pos += 1;
        }
    }
    if x != LOWER || pos != payload.len() {
        return Err(Error::Format);
    }
    Ok(out)
}

/// Decode one frame under a caller-owned output limit.
///
/// Model and length checks precede output allocation. Bit padding and payload
/// boundaries are exact. Range coding also checks its two final guard bits;
/// rANS checks its terminal state and exact byte consumption. Structurally valid
/// corruption can produce another valid message. Use external integrity checks.
///
/// # Errors
/// Returns the exact [`Error`] class for malformed input or an exceeded limit.
pub fn decode(frame: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    if frame.len() > MAX_SYMBOLS * 2 + 64 {
        return Err(Error::Limit);
    }
    let tag = *frame.first().ok_or(Error::Truncated)?;
    if tag > 4 {
        return Err(Error::Format);
    }
    let n = usize::try_from(read_u32(frame, 1)?).map_err(|_| Error::Limit)?;
    if n > limit.min(MAX_SYMBOLS) {
        return Err(Error::Limit);
    }
    if tag == 0 {
        let payload = &frame[5..];
        if payload.len() != n {
            return Err(Error::Format);
        }
        if payload.iter().any(|&s| s > 3) {
            return Err(Error::Symbol);
        }
        return Ok(payload.to_vec());
    }
    if tag == 4 {
        let payload = &frame[5..];
        let len = n * 2;
        if payload.len() != len.div_ceil(8) {
            return Err(Error::Format);
        }
        if !len.is_multiple_of(8)
            && payload
                .last()
                .is_some_and(|&v| v & ((1 << (8 - len % 8)) - 1) != 0)
        {
            return Err(Error::Format);
        }
        let mut reader = Reader {
            bytes: payload,
            len,
            pos: 0,
        };
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let value = reader.bit()? * 2 + reader.bit()?;
            out.push(u8::try_from(value).expect("two bits"));
        }
        return Ok(out);
    }
    if frame.len() < 17 {
        return Err(Error::Truncated);
    }
    let mut f = [0; 4];
    for (i, freq) in f.iter_mut().enumerate() {
        *freq = u16::from_le_bytes([frame[5 + i * 2], frame[6 + i * 2]]);
    }
    let c = cumulative(f)?;
    let len = usize::try_from(read_u32(frame, 13)?).map_err(|_| Error::Limit)?;
    let payload = &frame[17..];
    if len.div_ceil(8) != payload.len() || len > n * 8 + 64 {
        return Err(Error::Format);
    }
    if !len.is_multiple_of(8)
        && payload
            .last()
            .is_some_and(|&v| v & ((1 << (8 - len % 8)) - 1) != 0)
    {
        return Err(Error::Format);
    }
    let mut bits = Reader {
        bytes: payload,
        len,
        pos: 0,
    };
    match tag {
        1 => {
            let prefixes = canonical(f)?;
            let mut out = Vec::with_capacity(n);
            for _ in 0..n {
                let mut code = 0;
                let mut found = false;
                for width in 1..=3 {
                    code = code * 2 + u8::try_from(bits.bit()?).expect("bit");
                    if let Some(s) = prefixes.iter().position(|&pair| pair == (code, width)) {
                        out.push(u8::try_from(s).expect("symbol"));
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Err(Error::Format);
                }
            }
            if bits.pos != bits.len {
                return Err(Error::Format);
            }
            Ok(out)
        }
        2 => range_decode(n, c, &mut bits),
        3 if len.is_multiple_of(8) => rans_decode(n, f, c, payload),
        _ => Err(Error::Format),
    }
}

/// Generate deterministic workloads with distinct model and ordering behavior.
///
/// `kind` is `uniform`, `skew`, `shift`, or `single`; other names use uniform.
/// This fixture generator is separate from codec correctness logic.
#[must_use]
pub fn workload(n: usize, kind: &str) -> Vec<u8> {
    let mut state = 0x81c0_ffee_u64;
    (0..n)
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = u8::try_from(state & 255).expect("low byte");
            match kind {
                "single" => 0,
                "skew" => {
                    if value < 240 {
                        0
                    } else {
                        1 + value % 3
                    }
                }
                "shift" => {
                    if i < n / 2 {
                        0
                    } else {
                        3
                    }
                }
                _ => value % 4,
            }
        })
        .collect()
}
