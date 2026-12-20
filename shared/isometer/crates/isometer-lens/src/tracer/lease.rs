use modulus::BrickProjectionRevision;

use super::types::BrickRevision;

#[derive(Clone, Copy, Debug)]
pub struct LeasedAtlas<'a> {
    pub buffer: &'a wgpu::Buffer,
    pub offset: u64,
    pub size: u64,
    pub source_origin: [u32; 3],
    pub source_bytes_per_row: u32,
    pub source_rows_per_image: u32,
    pub slot_origin: [u32; 3],
    pub extent: [u32; 3],
    pub revision: BrickRevision,
    pub projection_revision: BrickProjectionRevision,
    pub read_epoch: u64,
}

impl LeasedAtlas<'_> {
    pub fn byte_len(&self) -> u64 {
        self.extent
            .into_iter()
            .try_fold(1u64, |total, axis| total.checked_mul(u64::from(axis)))
            .unwrap_or(u64::MAX)
    }

    pub fn fits(&self) -> bool {
        if self.extent.contains(&0)
            || self.source_bytes_per_row == 0
            || self.source_rows_per_image == 0
        {
            return false;
        }
        let Some(source_x_end) = self.source_origin[0].checked_add(self.extent[0]) else {
            return false;
        };
        let Some(source_y_end) = self.source_origin[1].checked_add(self.extent[1]) else {
            return false;
        };
        if source_x_end > self.source_bytes_per_row || source_y_end > self.source_rows_per_image {
            return false;
        }
        self.source_end().is_some_and(|end| end <= self.size)
    }

    pub fn copyable_into(&self, atlas_extent: [u32; 3]) -> bool {
        let destination_fits = (0..3).all(|axis| {
            self.slot_origin[axis]
                .checked_add(self.extent[axis])
                .is_some_and(|end| end <= atlas_extent[axis])
        });
        let alignment = wgpu::COPY_BUFFER_ALIGNMENT;
        self.fits()
            && destination_fits
            && self.extent[0].is_multiple_of(alignment as u32)
            && self.source_bytes_per_row.is_multiple_of(alignment as u32)
            && self
                .source_start()
                .and_then(|start| self.offset.checked_add(start))
                .is_some_and(|start| start.is_multiple_of(alignment))
    }

    pub fn covers(&self, origin: [u32; 3], extent: [u32; 3]) -> bool {
        (0..3).all(|axis| {
            let Some(required_end) = origin[axis].checked_add(extent[axis]) else {
                return false;
            };
            let Some(leased_end) = self.slot_origin[axis].checked_add(self.extent[axis]) else {
                return false;
            };
            origin[axis] >= self.slot_origin[axis] && required_end <= leased_end
        })
    }

    fn source_start(&self) -> Option<u64> {
        let bytes_per_row = u64::from(self.source_bytes_per_row);
        let rows_per_image = u64::from(self.source_rows_per_image);
        let image_stride = bytes_per_row.checked_mul(rows_per_image)?;
        u64::from(self.source_origin[2])
            .checked_mul(image_stride)?
            .checked_add(u64::from(self.source_origin[1]).checked_mul(bytes_per_row)?)?
            .checked_add(u64::from(self.source_origin[0]))
    }

    fn source_end(&self) -> Option<u64> {
        let bytes_per_row = u64::from(self.source_bytes_per_row);
        let rows_per_image = u64::from(self.source_rows_per_image);
        let image_stride = bytes_per_row.checked_mul(rows_per_image)?;
        self.source_start()?
            .checked_add(u64::from(self.extent[2] - 1).checked_mul(image_stride)?)?
            .checked_add(u64::from(self.extent[1] - 1).checked_mul(bytes_per_row)?)?
            .checked_add(u64::from(self.extent[0]))
    }
}
