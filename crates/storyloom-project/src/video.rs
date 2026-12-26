//! Bounded single-stream Motion JPEG AVI index. No audio, OpenDML or external codecs.
use super::Result;
use std::ops::Range;
const MAX_VIDEO: usize = 64 * 1024 * 1024;
const MAX_FRAMES: usize = 3600;
#[derive(Debug, Clone)]
struct Chunk {
    tag: [u8; 4],
    data: Range<usize>,
}
fn u32_at(bytes: &[u8], i: usize) -> Result<u32> {
    let raw = bytes.get(i..i + 4).ok_or("truncated AVI header")?;
    Ok(u32::from_le_bytes(
        raw.try_into().expect("four checked bytes"),
    ))
}
fn chunks(bytes: &[u8], range: Range<usize>) -> Result<Vec<Chunk>> {
    let mut result = Vec::new();
    let mut p = range.start;
    while p < range.end {
        if result.len() >= MAX_FRAMES + 64 {
            return Err("AVI chunk count exceeded".into());
        }
        if range.end - p < 8 {
            return Err("truncated AVI chunk".into());
        }
        let tag = bytes[p..p + 4].try_into().expect("checked chunk header");
        let len = u32_at(bytes, p + 4)? as usize;
        let start = p + 8;
        if len > range.end - start {
            return Err("AVI chunk outside container".into());
        }
        let end = start + len;
        result.push(Chunk {
            tag,
            data: start..end,
        });
        p = end + (len % 2);
        if p > range.end {
            return Err("missing AVI padding".into());
        }
    }
    Ok(result)
}
fn only<'a>(list: &'a [Chunk], pred: &dyn Fn(&Chunk) -> bool) -> Result<&'a Chunk> {
    let mut matches = list.iter().filter(|c| pred(c));
    let first = matches.next().ok_or("required AVI chunk missing")?;
    if matches.next().is_some() {
        return Err("duplicate AVI chunk".into());
    }
    Ok(first)
}
fn list(bytes: &[u8], root: &[Chunk], name: &[u8; 4]) -> Result<Vec<Chunk>> {
    let c = only(root, &|c| {
        c.tag == *b"LIST"
            && c.data.len() >= 4
            && bytes.get(c.data.start..c.data.start + 4) == Some(name)
    })?;
    chunks(bytes, c.data.start + 4..c.data.end)
}
/// Read baseline SOF dimensions before any host decoder allocates pixel buffers.
fn jpeg_dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    let mut p = 2;
    while p + 4 <= bytes.len() {
        if bytes[p] != 0xff {
            return Err("invalid JPEG marker".into());
        }
        while p < bytes.len() && bytes[p] == 0xff {
            p += 1;
        }
        let marker = *bytes.get(p).ok_or("truncated JPEG marker")?;
        p += 1;
        if marker == 0xda || marker == 0xd9 {
            return Err("missing baseline JPEG frame header".into());
        }
        let length = u16::from_be_bytes(
            bytes
                .get(p..p + 2)
                .ok_or("truncated JPEG segment")?
                .try_into()
                .expect("two bytes"),
        ) as usize;
        if length < 2 || p + length > bytes.len() {
            return Err("invalid JPEG segment length".into());
        }
        if matches!(marker, 0xc1..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            return Err("non-baseline JPEG frame".into());
        }
        if marker == 0xc0 {
            if length < 8 || bytes[p + 2] != 8 || !matches!(bytes[p + 7], 1 | 3) {
                return Err("unsupported JPEG frame format".into());
            }
            let h = u16::from_be_bytes([bytes[p + 3], bytes[p + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[p + 5], bytes[p + 6]]) as u32;
            return Ok((w, h));
        }
        p += length;
    }
    Err("missing baseline JPEG frame header".into())
}
#[derive(Debug, Clone)]
pub struct VideoIndex {
    pub width: u32,
    pub height: u32,
    rate: u32,
    scale: u32,
    frames: Vec<Range<usize>>,
}
impl VideoIndex {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 12
            || bytes.len() > MAX_VIDEO
            || &bytes[..4] != b"RIFF"
            || &bytes[8..12] != b"AVI "
            || u32_at(bytes, 4)? as usize != bytes.len() - 8
        {
            return Err("invalid or oversized AVI container".into());
        }
        let root = chunks(bytes, 12..bytes.len())?;
        let hdrl = list(bytes, &root, b"hdrl")?;
        let avih = &bytes[only(&hdrl, &|c| c.tag == *b"avih")?.data.clone()];
        if avih.len() < 56 || u32_at(avih, 24)? != 1 {
            return Err("AVI requires exactly one video stream".into());
        }
        let width = u32_at(avih, 32)?;
        let height = u32_at(avih, 36)?;
        let count = u32_at(avih, 16)? as usize;
        if !(1..=1280).contains(&width)
            || !(1..=720).contains(&height)
            || !(1..=MAX_FRAMES).contains(&count)
        {
            return Err("AVI video dimensions or frame count exceed limits".into());
        }
        let strl = list(bytes, &hdrl, b"strl")?;
        let strh = &bytes[only(&strl, &|c| c.tag == *b"strh")?.data.clone()];
        let strf = &bytes[only(&strl, &|c| c.tag == *b"strf")?.data.clone()];
        if strh.len() < 56
            || &strh[..8] != b"vidsMJPG"
            || strf.len() < 40
            || &strf[16..20] != b"MJPG"
            || u32_at(strf, 4)? != width
            || u32_at(strf, 8)? != height
            || u32_at(strh, 32)? as usize != count
        {
            return Err("unsupported AVI stream or dimensions".into());
        }
        let scale = u32_at(strh, 20)?;
        let rate = u32_at(strh, 24)?;
        if scale == 0
            || rate == 0
            || rate < scale
            || u64::from(rate) > u64::from(scale) * 30
            || count as u64 * 1000 * u64::from(scale) > 120_000 * u64::from(rate)
        {
            return Err("AVI rate or duration exceeds limits".into());
        }
        let mut frames = Vec::with_capacity(count);
        for c in list(bytes, &root, b"movi")? {
            if c.tag == *b"JUNK" {
                continue;
            }
            let frame = &bytes[c.data.clone()];
            if !matches!(&c.tag, b"00dc" | b"00db")
                || frame.len() < 4
                || frame.len() > 4 * 1024 * 1024
                || !frame.starts_with(&[0xff, 0xd8])
                || !frame.ends_with(&[0xff, 0xd9])
            {
                return Err("unsupported or malformed AVI frame".into());
            }
            if jpeg_dimensions(frame)? != (width, height) {
                return Err("JPEG frame dimensions differ from AVI header".into());
            }
            frames.push(c.data);
        }
        if frames.len() != count {
            return Err("AVI frame count mismatch".into());
        }
        Ok(Self {
            width,
            height,
            rate,
            scale,
            frames,
        })
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn interval_ms(&self) -> u32 {
        (1000 * u64::from(self.scale) / u64::from(self.rate)) as u32
    }
    pub fn duration_ms(&self) -> u32 {
        (self.frames.len() as u64 * 1000 * u64::from(self.scale)).div_ceil(u64::from(self.rate))
            as u32
    }
    pub fn frame_at(&self, ms: u32) -> usize {
        ((u64::from(ms) * u64::from(self.rate) / (1000 * u64::from(self.scale))) as usize)
            .min(self.frames.len() - 1)
    }
    pub fn frame<'a>(&self, bytes: &'a [u8], index: usize) -> Option<&'a [u8]> {
        bytes.get(self.frames.get(index)?.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const VIDEO: &[u8] = include_bytes!("../../../examples/video-fixture.avi");
    fn patch(offset: usize, data: &[u8]) {
        let mut movie = VIDEO.to_vec();
        movie[offset..offset + data.len()].copy_from_slice(data);
        assert!(
            VideoIndex::parse(&movie).is_err(),
            "accepted at {offset} {data:?}"
        );
    }
    #[test]
    fn rejects_each_header_constraint() {
        assert!(VideoIndex::parse(&[]).is_err());
        patch(8, b"WEBM");
        for (offset, number) in [
            (4, 0),
            (24 + 4, 24),
            (24 + 8 + 24, 2),
            (24 + 8 + 32, 0),
            (24 + 8 + 32, 1281),
            (24 + 8 + 36, 0),
            (24 + 8 + 36, 721),
            (24 + 8 + 16, 0),
            (24 + 8 + 16, 3601),
            (100 + 4, 28),
            (164 + 4, 20),
            (164 + 8 + 4, 159),
            (164 + 8 + 8, 91),
            (100 + 8 + 32, 23),
            (100 + 8 + 20, 0),
            (100 + 8 + 24, 0),
            (100 + 8 + 24, 31),
        ] {
            patch(offset, &(number as u32).to_le_bytes());
        }
        patch(0, b"RIFX");
        patch(100 + 8, b"auds");
        patch(164 + 8 + 16, b"DIVX");
        patch(5678, b"01dc");
        patch(5678 + 4, &2u32.to_le_bytes());
        patch(5678 + 8, b"\0\0");
        patch(5678 + 8 + 1633 - 2, b"\0\0");
        let oversized = vec![0; MAX_VIDEO + 1];
        assert!(VideoIndex::parse(&oversized).is_err());
        let mut bad = VIDEO.to_vec();
        bad[100 + 8 + 20..100 + 8 + 24].copy_from_slice(&10u32.to_le_bytes());
        assert!(VideoIndex::parse(&bad).is_ok());
        bad[100 + 8 + 24..100 + 8 + 28].copy_from_slice(&9u32.to_le_bytes());
        assert!(VideoIndex::parse(&bad).is_err());
        let mut data = VIDEO.to_vec();
        data[5678..5682].copy_from_slice(b"JUNK");
        assert!(VideoIndex::parse(&data).is_err());
    }
    #[test]
    fn chunk_envelopes_and_duplicate_lists() {
        assert!(u32_at(&[], 0).is_err());
        assert!(chunks(&[0; 7], 0..7).is_err());
        assert!(chunks(b"JUNK\x09\x00\x00\x00", 0..8).is_err());
        assert!(chunks(b"JUNK\x01\x00\x00\x00X", 0..9).is_err());
        let duplicate = b"LIST\x04\0\0\0hdrlLIST\x04\0\0\0hdrl";
        let root = chunks(duplicate, 0..duplicate.len()).unwrap();
        assert!(list(duplicate, &root, b"hdrl").is_err());
        assert!(list(duplicate, &root, b"movi").is_err());
        let empty = b"LIST\x00\0\0\0";
        let root = chunks(empty, 0..8).unwrap();
        assert!(list(empty, &root, b"hdrl").is_err());
        let many = b"JUNK\x00\0\0\0".repeat(MAX_FRAMES + 65);
        assert!(chunks(&many, 0..many.len()).is_err());
    }
    #[test]
    fn malformed_jpeg_headers() {
        assert!(jpeg_dimensions(&[255, 216]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 0, 2, 0, 0]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 255, 255, 255]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 255, 255, 192, 0]).is_err());
        for marker in [0xda, 0xd9, 0xc2] {
            assert!(jpeg_dimensions(&[255, 216, 255, marker, 0, 2]).is_err());
        }
        assert!(jpeg_dimensions(&[255, 216, 255, 192, 0, 1]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 192, 0, 9]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 192, 0, 2]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 192, 0, 8, 12, 0, 90, 0, 160, 3]).is_err());
        assert!(jpeg_dimensions(&[255, 216, 255, 192, 0, 8, 8, 0, 90, 0, 160, 4]).is_err());
        assert_eq!(
            jpeg_dimensions(&[255, 216, 255, 255, 192, 0, 8, 8, 0, 90, 0, 160, 1]).unwrap(),
            (160, 90)
        );
        let index = VideoIndex::parse(VIDEO).unwrap();
        assert!(index.frame(&[], 0).is_none());
        let mut wrong = VIDEO.to_vec();
        let start = index.frames[0].start;
        let sof = wrong[start..index.frames[0].end]
            .windows(2)
            .position(|b| b == [255, 192])
            .unwrap()
            + start;
        wrong[sof + 6] ^= 1;
        assert!(VideoIndex::parse(&wrong).is_err());
    }
}

#[cfg(test)]
mod bounds_tests {
    use super::*;
    const FIXTURE: &[u8] = include_bytes!("../../../examples/video-fixture.avi");
    fn chunk(tag: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = tag.to_vec();
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        if !data.len().is_multiple_of(2) {
            v.push(0);
        }
        v
    }
    fn list(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = name.to_vec();
        v.extend(data);
        chunk(b"LIST", &v)
    }
    fn container(avih: &[u8], strh: &[u8], strf: &[u8], frame: &[u8]) -> Vec<u8> {
        let mut stream = chunk(b"strh", strh);
        stream.extend(chunk(b"strf", strf));
        let mut header = chunk(b"avih", avih);
        header.extend(chunk(b"LIST", &[]));
        header.extend(list(b"strl", &stream));
        let mut root = b"AVI ".to_vec();
        root.extend(chunk(b"LIST", &[]));
        root.extend(list(b"hdrl", &header));
        root.extend(list(b"movi", &chunk(b"00dc", frame)));
        chunk(b"RIFF", &root)
    }
    #[test]
    fn duplicate_required_header_chunks() {
        let a = chunk(b"avih", &FIXTURE[32..88]);
        let h = chunk(b"strh", &FIXTURE[108..164]);
        let f = chunk(b"strf", &FIXTURE[172..212]);
        for duplicate in [b"avih", b"strh", b"strf"] {
            let mut stream = h.clone();
            stream.extend(&f);
            if duplicate == b"strh" {
                stream.extend(&h);
            }
            if duplicate == b"strf" {
                stream.extend(&f);
            }
            let mut header = a.clone();
            if duplicate == b"avih" {
                header.extend(&a);
            }
            header.extend(list(b"strl", &stream));
            let mut root = b"AVI ".to_vec();
            root.extend(list(b"hdrl", &header));
            root.extend(list(b"movi", &[]));
            assert!(VideoIndex::parse(&chunk(b"RIFF", &root)).is_err());
        }
    }
    #[test]
    fn short_headers_and_limits_in_valid_envelopes() {
        let a = &FIXTURE[32..88];
        let h = &FIXTURE[108..164];
        let f = &FIXTURE[172..212];
        let frame = &FIXTURE[5686..5686 + 1633];
        for bad in [
            container(&a[..30], h, f, frame),
            container(a, &h[..26], f, frame),
            container(a, h, &f[..20], frame),
            container(a, h, f, &[1, 2]),
            container(a, h, f, &vec![0; 4 * 1024 * 1024 + 1]),
        ] {
            assert!(VideoIndex::parse(&bad).is_err());
        }
        let mut avih = a.to_vec();
        avih[16..20].copy_from_slice(&3600u32.to_le_bytes());
        let mut strh = h.to_vec();
        strh[32..36].copy_from_slice(&3600u32.to_le_bytes());
        assert!(VideoIndex::parse(&container(&avih, &strh, f, frame)).is_err());
    }
}
