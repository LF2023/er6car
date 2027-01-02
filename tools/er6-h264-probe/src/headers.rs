use crate::bits::{Bits, Result};
macro_rules! header {
    ($name: ident {
        $($key: ident: $ty: ty), + $(, )?
    }) => {

        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        pub struct $name {
            $(pub $key: $ty), +
        }

        impl $name {
            pub fn json(&self) -> String {
                let pairs = [$(format!("\"{}\":{}", stringify!($key), self.$key.scalar())), +];
                format!("{{{}}}", pairs.join(","))
            }
        }
    }
}

trait Scalar {
    fn scalar(self) -> String;
}

impl Scalar for u32 {
    fn scalar(self) -> String {
        self.to_string()
    }
}

impl Scalar for u8 {
    fn scalar(self) -> String {
        self.to_string()
    }
}

impl Scalar for bool {
    fn scalar(self) -> String {
        self.to_string()
    }
}

impl Scalar for Option<u32> {
    fn scalar(self) -> String {
        self.map_or_else(|| "null".into(), |v| v.to_string())
    }
}

header!(Sps {
    profile_idc: u32, level_idc: u32, seq_parameter_set_id: u32, chroma_format_idc: u32,
    separate_colour_plane_flag: bool, bit_depth_luma: u32, bit_depth_chroma: u32,
    log2_max_frame_num_minus4: u32, pic_order_cnt_type: u32, log2_max_pic_order_cnt_lsb_minus4: Option<u32>,
    pic_width_in_mbs_minus1: u32, pic_height_in_map_units_minus1: u32, frame_mbs_only_flag: bool,
    crop_left: u32, crop_right: u32, crop_top: u32, crop_bottom: u32, width: u32, height: u32
});

header!(Pps {
    pic_parameter_set_id: u32, seq_parameter_set_id: u32, entropy_coding_mode_flag: bool
});

header!(Slice {
    first_mb_in_slice: u32, slice_type: u32, pic_parameter_set_id: u32, frame_num: u32, idr_pic_id: Option<u32>, field_pic_flag: bool, bottom_field_flag: bool, nal_ref_idc: u8, nal_unit_type: u8
});

fn scaling(b: &mut Bits, count: u32) -> Result<()> {
    for i in 0..count {
        if b.flag()? {
            let mut scale = 8;
            for _ in 0..if i<6 {
                16
            } else {
                64
            }

           {
                let delta = b.se()?;
                if !(-128..=127).contains(&delta) {
                    return Err("bad_scale");
                }

                scale = (scale + delta + 256) % 256;
                if scale == 0 {
                    break;
                }
            }
        }
    }

    Ok(())
}

fn hrd(b: &mut Bits) -> Result<()> {
    let count = b.bounded(31)?+1;
    b.read(8)?;
    for _ in 0..count {
        b.ue()?;
        b.ue()?;
        b.flag()?;
    }

    b.read(20)?;
    Ok(())
}
// Consume optional VUI fields to detect truncation beyond the cropping flags.
fn vui(b: &mut Bits) -> Result<()> {
    if b.flag()? && b.read(8)? == 255 {
        b.read(32)?;
    }

    if b.flag()? {
        b.flag()?;
    }

    if b.flag()? {
        b.read(4)?;
        if b.flag()? {
            b.read(24)?;
        }
    }

    if b.flag()? {
        b.ue()?;
        b.ue()?;
    }

    if b.flag()? {
        b.read(32)?;
        b.read(32)?;
        b.flag()?;
    }

    let nal = b.flag()?;
    if nal {
        hrd(b)?;
    }

    let vcl = b.flag()?;
    if vcl {
        hrd(b)?;
    }

    if nal || vcl {
        b.flag()?;
    }

    b.flag()?;
    if b.flag()? {
        b.flag()?;
        for _ in 0..6 {
            b.ue()?;
        }
    }

    Ok(())
}

pub fn sps(data: &[u8]) -> Result<Sps> {
    let b = &mut Bits::new(data)?;
    let profile_idc = b.read(8)?;
    if b.read(8)?&3 != 0 {
        return Err("reserved_bits");
    }

    let level_idc = b.read(8)?;
    let seq_parameter_set_id = b.bounded(31)?;
    let mut chroma_format_idc = 1;
    let mut separate_colour_plane_flag = false;
    let (mut bit_depth_luma, mut bit_depth_chroma) = (8, 8);
    if matches!(profile_idc, 44 | 83 | 86 | 100 | 110 | 118 | 122 | 128 | 134 | 135 | 138 | 139 | 144 | 244) {
        chroma_format_idc = b.bounded(3)?;
        separate_colour_plane_flag = chroma_format_idc == 3 && b.flag()?;
        bit_depth_luma = 8 + b.bounded(6)?;
        bit_depth_chroma = 8 + b.bounded(6)?;
        b.flag()?;
        if b.flag()? {
            scaling(b, if chroma_format_idc == 3 {
                12
            } else {
                8
            })?
        }
    }

    let log2_max_frame_num_minus4 = b.bounded(12)?;
    let pic_order_cnt_type = b.bounded(2)?;
    let log2_max_pic_order_cnt_lsb_minus4 = match pic_order_cnt_type {
        0 => Some(b.bounded(12)?),
        1 => {
            b.flag()?;
            b.se()?;
            b.se()?;
            for _ in 0..b.bounded(255)? {
                b.se()?;
            }

            None
        },
        _ => None
    };
    b.bounded(16)?;
    b.flag()?;
    let pic_width_in_mbs_minus1 = b.bounded(65535)?;
    let pic_height_in_map_units_minus1 = b.bounded(65535)?;
    let frame_mbs_only_flag = b.flag()?;
    if !frame_mbs_only_flag {
        b.flag()?;
    }

    b.flag()?;
    let (crop_left, crop_right, crop_top, crop_bottom) = if b.flag()? {
        (b.ue()?, b.ue()?, b.ue()?, b.ue()?)
    } else {
        (0, 0, 0, 0)
    };
    if b.flag()? {
        vui(b)?;
    }

    let rows = if frame_mbs_only_flag {
        1
    } else {
        2
    };
    let (sx, sy) = match chroma_format_idc {
        1 => (2, 2), 2 => (2, 1), _ => (1, 1)
    };
    let crop = |size: u32, a: u32, c: u32, unit: u32| {
        a.checked_add(c).and_then(|v| v.checked_mul(unit)).and_then(|v| size.checked_sub(v)).filter(|&v|v > 0).ok_or("bad_crop")
    };
    let width = crop((pic_width_in_mbs_minus1 + 1)*16, crop_left, crop_right, sx)?;
    let height = crop((pic_height_in_map_units_minus1 + 1)*16 * rows, crop_top, crop_bottom, sy * rows)?;
    Ok(Sps {
        profile_idc, level_idc, seq_parameter_set_id, chroma_format_idc, separate_colour_plane_flag, bit_depth_luma, bit_depth_chroma, log2_max_frame_num_minus4, pic_order_cnt_type, log2_max_pic_order_cnt_lsb_minus4, pic_width_in_mbs_minus1, pic_height_in_map_units_minus1, frame_mbs_only_flag, crop_left, crop_right, crop_top, crop_bottom, width, height
    })
}

pub fn pps(data: &[u8]) -> Result<Pps> {
    let mut b = Bits::new(data)?;
    Ok(Pps {
        pic_parameter_set_id: b.bounded(255)?, seq_parameter_set_id: b.bounded(31)?, entropy_coding_mode_flag: b.flag()?
    })
}

pub fn slice(b: &mut Bits, s: &Sps, head: (u32, u32, u32), nal_ref_idc: u8, nal_unit_type: u8) -> Result<Slice> {
    let (first_mb_in_slice, slice_type, pic_parameter_set_id) = head;
    if s.separate_colour_plane_flag {
        b.read(2)?;
    }

    let frame_num = b.read(s.log2_max_frame_num_minus4 + 4)?;
    let field_pic_flag = !s.frame_mbs_only_flag && b.flag()?;
    let bottom_field_flag = field_pic_flag && b.flag()?;
    let idr_pic_id = if nal_unit_type == 5 {
        Some(b.bounded(65535)?)
    } else {
        None
    };
    Ok(Slice {
        first_mb_in_slice, slice_type, pic_parameter_set_id, frame_num, idr_pic_id, field_pic_flag, bottom_field_flag, nal_ref_idc, nal_unit_type
    })
}
