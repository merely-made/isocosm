use modulus::BrickProjectionRevision;

use super::types::BrickRevision;

#[derive(Clone, Copy, Debug)]
pub enum AtlasSource<'a> {
    Buffer(&'a wgpu::Buffer),
    #[cfg(feature = "resident-atlas")]
    Pages(&'a conatus::resident::PagedView),
}

#[derive(Clone, Copy, Debug)]
pub struct LeasedAtlas<'a> {
    pub source: AtlasSource<'a>,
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

impl<'a> LeasedAtlas<'a> {
    #[cfg(feature = "resident-atlas")]
    pub fn pages(
        view: &'a conatus::resident::PagedView,
        projection_revision: BrickProjectionRevision,
        source_origin: [u32; 3],
        slot_origin: [u32; 3],
        extent: [u32; 3],
    ) -> Option<Self> {
        let layout = view.layout();
        let stamp = view.stamp();
        let lease = Self {
            source: AtlasSource::Pages(view),
            offset: 0,
            size: layout.byte_len() as u64,
            source_origin,
            source_bytes_per_row: layout.shape[2].try_into().ok()?,
            source_rows_per_image: layout.shape[1].try_into().ok()?,
            slot_origin,
            extent,
            revision: BrickRevision(stamp.revision),
            projection_revision,
            read_epoch: stamp.valid_read_epoch.get(),
        };
        lease.fits().then_some(lease)
    }

    pub fn byte_len(&self) -> u64 {
        self.extent
            .into_iter()
            .try_fold(1u64, |total, axis| total.checked_mul(u64::from(axis)))
            .unwrap_or(u64::MAX)
    }

    pub(super) fn row(&self, y: u32, z: u32, mut copy: impl FnMut(wgpu::BufferSlice<'_>)) -> bool {
        let row = u64::from(self.source_origin[2] + z) * u64::from(self.source_rows_per_image)
            + u64::from(self.source_origin[1] + y);
        let start = self.offset
            + row * u64::from(self.source_bytes_per_row)
            + u64::from(self.source_origin[0]);
        let width = u64::from(self.extent[0]);
        match self.source {
            AtlasSource::Buffer(buffer) => copy(buffer.slice(start..start + width)),
            #[cfg(feature = "resident-atlas")]
            AtlasSource::Pages(view) => {
                let Ok(slices) = view.slices(start, width) else {
                    return false;
                };
                slices.for_each(copy);
            },
        }
        true
    }

    pub fn fits(&self) -> bool {
        let Some(limit) = self.offset.checked_add(self.size) else {
            return false;
        };
        match self.source {
            AtlasSource::Buffer(buffer) => {
                if limit > buffer.size() || !buffer.usage().contains(wgpu::BufferUsages::COPY_SRC) {
                    return false;
                }
            },
            #[cfg(feature = "resident-atlas")]
            AtlasSource::Pages(view) => {
                let layout = view.layout();
                if layout.element_type != conatus::resident::PlaneElementType::U8
                    || limit > layout.byte_len() as u64
                    || self.revision.0 != view.stamp().revision
                    || self.read_epoch != view.stamp().valid_read_epoch.get()
                    || self.source_rows_per_image as usize != layout.shape[1]
                    || self.source_bytes_per_row as usize != layout.shape[2]
                    || self.offset != 0
                {
                    return false;
                }
            },
        }
        if self.extent.contains(&0)
            || self.source_origin[2].checked_add(self.extent[2]).is_none()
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
