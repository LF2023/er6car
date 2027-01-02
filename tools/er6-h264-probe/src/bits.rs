pub type Result<T> = std::result::Result<T, &'static str>;
pub fn unescape(data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut zeros = 0;
    for (i, &b) in data.iter().enumerate() {
        if zeros == 2 {
            if b == 3 {
                if !matches!(data.get(i + 1), Some(0..=3)) {
                    return Err("bad_escape");
                }

                zeros = 0;
                continue;
            }

            if b<3 {
                return Err("missing_escape");
            }
        }

        zeros = if b == 0 {
            zeros + 1
        } else {
            0
        };
        out.push(b);
    }

    Ok(out)
}
// Exclude rbsp_stop_one_bit and padding so they cannot complete a missing field.
pub struct Bits<'a> {
    data: &'a [u8], pos: u64, end: u64
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self> {
        let last = data.last().filter(| && b|b != 0).ok_or("empty_rbsp")?;
        Ok(Self {
            data, pos: 0, end: data.len() as u64 * 8 - 1 - u64::from(last.trailing_zeros())
        })
    }

    pub fn read(&mut self, n: u32) -> Result<u32> {
        if n > 32 || self.pos + u64::from(n)>self.end {
            return Err("truncated");
        }

        let mut v = 0;
        for _ in 0..n {
            v = (v << 1)|u32::from((self.data[(self.pos / 8) as usize]>>(7 - self.pos % 8))&1);
            self.pos += 1;
        }

        Ok(v)
    }

    pub fn flag(&mut self) -> Result<bool> {
        Ok(self.read(1)? != 0)
    }

    pub fn ue(&mut self) -> Result<u32> {
        let mut n = 0;
        while !self.flag()? {
            n += 1;
            if n > 32 {
                return Err("golomb_overflow");
            }
        }

        let code = (1u64 << n) - 1 + u64::from(self.read(n)?);
        u32::try_from(code).map_err(|_| "golomb_overflow")
    }

    pub fn bounded(&mut self, max: u32) -> Result<u32> {
        let x = self.ue()?;
        if x>max {
            Err("out_of_range")
        } else {
            Ok(x)
        }
    }

    pub fn se(&mut self) -> Result<i32> {
        let v = self.ue()?;
        if v % 2 == 0 {
            Ok(-((v / 2) as i32))
        } else {
            i32::try_from(v / 2 + 1).map_err(|_| "signed_overflow")
        }
    }
}
