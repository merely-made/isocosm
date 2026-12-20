use std::ops::{Deref, DerefMut};

use isometer_core::{AttachError, Attachment, BodyDocument, PartId, PartOrigin, VolumeRef};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SpeciesId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Origin {
    Founding,
    Incorporated {
        from_species: SpeciesId,
        from_part: PartId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Provenance {
    pub origin: Origin,
    pub epoch: u64,
}

impl Provenance {
    pub fn founding() -> Self {
        Self {
            origin: Origin::Founding,
            epoch: 0,
        }
    }

    pub fn tag(&self) -> Option<u64> {
        match self.origin {
            Origin::Founding => None,
            Origin::Incorporated { from_species, .. } => Some(u64::from(from_species.0) + 1),
        }
    }
}

impl From<&Provenance> for PartOrigin {
    fn from(provenance: &Provenance) -> Self {
        match provenance.origin {
            Origin::Founding => PartOrigin {
                from_species: None,
                from_part: None,
                epoch: provenance.epoch,
            },
            Origin::Incorporated {
                from_species,
                from_part,
            } => PartOrigin {
                from_species: Some(from_species.0),
                from_part: Some(from_part.0),
                epoch: provenance.epoch,
            },
        }
    }
}

impl From<&PartOrigin> for Provenance {
    fn from(origin: &PartOrigin) -> Self {
        let incorporated = match (origin.from_species, origin.from_part) {
            (Some(species), Some(part)) => Origin::Incorporated {
                from_species: SpeciesId(species),
                from_part: PartId(part),
            },
            _ => Origin::Founding,
        };
        Provenance {
            origin: incorporated,
            epoch: origin.epoch,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Lineal {
    pub mass_mg: u64,
    pub provenance: Provenance,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LineageBody {
    doc: BodyDocument,
    species: SpeciesId,
    lineals: Vec<Lineal>,
}

impl Deref for LineageBody {
    type Target = BodyDocument;

    fn deref(&self) -> &BodyDocument {
        &self.doc
    }
}

impl DerefMut for LineageBody {
    fn deref_mut(&mut self) -> &mut BodyDocument {
        &mut self.doc
    }
}

impl LineageBody {
    pub fn snapshot(
        species: SpeciesId, entity: &crate::schema::Entity, rules: &crate::rules::Rules,
    ) -> crate::Result<Self> {
        let doc = entity.body.as_ref().ok_or("a native body with no document")?;
        let mut lineals = Vec::with_capacity(doc.parts.len());
        for (index, geo) in doc.parts.iter().enumerate() {
            if geo.id != PartId(index as u32) || geo.origin.is_some()
                || entity.parts.get(&geo.id).is_some_and(|part| part.graft_origin.is_some()) {
                return Err("native snapshot needs contiguous ids and resolved founding provenance".into());
            }
            let mass_mg = entity.parts.get(&geo.id).map(|part| {
                part.matter.iter().filter(|(key, _)| matches!(rules.accounts.get(*key),
                    Some(crate::rules::AccountKind::Matter { reserve: false, provision: false, .. })))
                    .try_fold(0u64, |total, (_, n)| total.checked_add(*n).ok_or("part mass overflow"))
            }).transpose()?.unwrap_or(0);
            lineals.push(Lineal { mass_mg, provenance: Provenance::founding() });
        }
        Ok(Self { doc: doc.clone(), species, lineals })
    }

    pub fn new(species: SpeciesId, volume: VolumeRef, mass_mg: u64, half_extent: [i32; 3]) -> Self {
        Self {
            doc: BodyDocument::new(volume, half_extent),
            species,
            lineals: vec![Lineal {
                mass_mg,
                provenance: Provenance::founding(),
            }],
        }
    }

    pub fn attach(
        &mut self,
        volume: VolumeRef,
        mass_mg: u64,
        half_extent: [i32; 3],
        attachment: Attachment,
        provenance: Provenance,
    ) -> Result<PartId, AttachError> {
        let tag = provenance.tag();
        let id = self.doc.attach(volume, half_extent, attachment, tag)?;
        self.lineals.push(Lineal {
            mass_mg,
            provenance,
        });
        Ok(id)
    }

    pub fn doc(&self) -> &BodyDocument {
        &self.doc
    }

    pub fn doc_mut(&mut self) -> &mut BodyDocument {
        &mut self.doc
    }

    pub fn into_doc(self) -> BodyDocument {
        self.doc
    }

    pub fn species(&self) -> SpeciesId {
        self.species
    }

    pub fn set_species(&mut self, species: SpeciesId) {
        self.species = species;
    }

    pub fn lineal(&self, id: PartId) -> Option<&Lineal> {
        self.lineals.get(id.0 as usize)
    }

    pub fn lineal_mut(&mut self, id: PartId) -> Option<&mut Lineal> {
        self.lineals.get_mut(id.0 as usize)
    }

    pub fn mass_mg(&self, id: PartId) -> u64 {
        self.lineal(id).map_or(0, |l| l.mass_mg)
    }

    pub fn set_mass_mg(&mut self, id: PartId, mass_mg: u64) {
        if let Some(l) = self.lineal_mut(id) {
            l.mass_mg = mass_mg;
        }
    }

    pub fn provenance(&self, id: PartId) -> Option<&Provenance> {
        self.lineal(id).map(|l| &l.provenance)
    }

    pub fn set_provenance(&mut self, id: PartId, provenance: Provenance) {
        if let Some(part) = self.doc.parts.get_mut(id.0 as usize) {
            part.origin = provenance.tag();
        }
        if let Some(l) = self.lineal_mut(id) {
            l.provenance = provenance;
        }
    }

    pub fn total_mass_mg(&self) -> u64 {
        self.doc.living().map(|p| self.mass_mg(p.id)).sum()
    }

    pub fn centre_of_mass(&self) -> [i32; 3] {
        self.doc.centre_of_mass(|id| self.mass_mg(id))
    }

    pub fn incorporated(&self) -> impl Iterator<Item = &isometer_core::Part> {
        self.doc.parts.iter().filter(move |p| {
            self.provenance(p.id)
                .is_some_and(|v| matches!(v.origin, Origin::Incorporated { .. }))
        })
    }

    pub fn part_origin(&self, id: PartId) -> PartOrigin {
        self.provenance(id)
            .map(PartOrigin::from)
            .unwrap_or_default()
    }
}
