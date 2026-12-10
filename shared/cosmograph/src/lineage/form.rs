// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The form genome (creature lineages brief §5.1, §5.3 and §11.2; cases
//! 1298, 1303 and 1304; hunks D8): what decides how each of a lineage's
//! parts looks inside its envelope. The recipe keeps topology; this keeps
//! the genes `isometer_core::form::express` reads, by a schema from the
//! world's catalogue. It sits on `schema::Lineage` and changes only by a
//! logged `Command::Form`.
//!
//! A member expresses the lineage's template moved by its own draw (case
//! 1304): each linkage group holds a count of levels and each gene a half
//! step, and a member's value is `template + (2l + 1 − levels) · half`,
//! `l` drawn once from `Entity::drawn` by the group. One level, or no
//! draw, is the template. The world's `forms.shapes` bounds the product of
//! levels over the groups one kind of part reads, which is that kind's
//! distinct volumes per revision.
//!
//! Built here: the types, a genome's admission, a member's values, and the
//! genes in a part's scope. Not built: drift and crossing of form genes
//! (§5.3), and morph odds on choice and flag groups (§11.2), which is why
//! those kinds take no step.

use crate::schema::*;
use crate::{Result, simulation::Simulation};
use isometer_core::{PartId, Role, form::FORM_GRAMMAR_V2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One turn, and one whole, in a gene's fixed point.
pub const GENE_UNIT: i32 = 4096;

/// Which of a genome's four seeded streams a gene belongs to. Only the
/// form stream's genes reach a part's voxels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stream {
    Form,
    Color,
    Pattern,
    Motion,
}

/// Which parts read a gene.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scope {
    /// Every part.
    Body,
    /// Parts of this role, read from their half-extents.
    Role(Role),
    /// Parts of this tagma, the first number of their situs.
    Tagma(u8),
    /// Parts of this shape name, `part-shape:*`.
    Shape(Key),
}

/// What a gene's number is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GeneKind {
    /// A value at 1/`GENE_UNIT`, within `min..=max`.
    Scalar { min: i32, max: i32 },
    /// A circular value, `GENE_UNIT` to the turn.
    Turn,
    /// A whole number within `min..=max`.
    Count { min: u8, max: u8 },
    /// An index into these choices.
    Choice(Vec<Key>),
    /// Nought or one.
    Flag,
}

/// One gene of a schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneDef {
    /// The key a shape block reads it by, `form:*`.
    pub key: Key,
    /// Its linkage group: inherited whole, and drawn as one in a member.
    pub linkage: Key,
    pub stream: Stream,
    pub scope: Scope,
    pub kind: GeneKind,
    /// Its mutation step, per mille of its range.
    pub sigma: u16,
}

/// A form schema: the genes a genome under it holds, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormSchema {
    pub genes: Vec<GeneDef>,
}

/// A world's form schemas and its budget of shapes (case 1304).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormCatalogue {
    pub schemas: BTreeMap<Key, FormSchema>,
    /// The most distinct volumes one kind of part may take per lineage
    /// revision: the bound on the product of levels it reads. Nought is
    /// one, every group locked.
    #[serde(default)]
    pub shapes: u32,
}

impl FormCatalogue {
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty() && self.shapes == 0
    }
}

/// A lineage's form genome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormGenome {
    /// A `FormSchema` in the world's catalogue.
    pub schema: Key,
    /// The schema's digest; gene-wise crossing needs equal prints.
    pub fingerprint: u64,
    /// The form grammar it was written for.
    pub grammar: u16,
    /// The seeds of its streams: form, color, pattern, motion.
    pub streams: [u64; 4],
    /// The template, index-aligned with the schema.
    pub genes: Vec<i32>,
    /// Levels by linkage group; a group absent has one, which locks it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub levels: BTreeMap<Key, u8>,
    /// The half step of each gene, index-aligned; empty, every step is
    /// nought.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<i32>,
}

impl FormSchema {
    /// The schema's fingerprint: the first eight bytes of its digest.
    pub fn fingerprint(&self) -> u64 {
        let hex = crate::digest(self);
        u64::from_str_radix(&hex[..16], 16).unwrap_or(0)
    }

    /// A genome holding each gene at the middle of its range, every group
    /// locked: the schema's plain template.
    pub fn template(&self, schema: &str, streams: [u64; 4]) -> FormGenome {
        let genes = self
            .genes
            .iter()
            .map(|g| match &g.kind {
                GeneKind::Scalar { min, max } => min + (max - min) / 2,
                GeneKind::Count { min, max } => i32::from(*min) + i32::from(max - min) / 2,
                GeneKind::Turn | GeneKind::Choice(_) | GeneKind::Flag => 0,
            })
            .collect();
        FormGenome {
            schema: schema.into(),
            fingerprint: self.fingerprint(),
            grammar: FORM_GRAMMAR_V2,
            streams,
            genes,
            levels: BTreeMap::new(),
            steps: Vec::new(),
        }
    }

    /// Whether the schema is one a genome can be held to.
    fn check(&self) -> Result<()> {
        let mut keys = BTreeSet::new();
        for g in &self.genes {
            if g.key.is_empty() || g.linkage.is_empty() {
                return Err("a form gene without a key or a linkage group".into());
            }
            if !keys.insert((&g.key, &g.scope)) {
                return Err("a form gene declared twice in one scope".into());
            }
            let sound = match &g.kind {
                GeneKind::Scalar { min, max } => min <= max,
                GeneKind::Count { min, max } => min <= max,
                GeneKind::Choice(of) => !of.is_empty() && of.len() <= usize::from(u8::MAX),
                GeneKind::Turn | GeneKind::Flag => true,
            };
            if !sound || g.sigma > 1000 {
                return Err("a form gene with an empty range or a step past its range".into());
            }
        }
        Ok(())
    }

    /// The scopes a part of `role`, `tagma` and `shape` reads, widest
    /// first: the order its genes are listed in, so the narrowest wins.
    fn rank(scope: &Scope, role: Role, tagma: Option<u8>, shape: &str) -> Option<u8> {
        match scope {
            Scope::Body => Some(0),
            Scope::Role(r) if *r == role => Some(1),
            Scope::Tagma(t) if Some(*t) == tagma => Some(2),
            Scope::Shape(s) if !shape.is_empty() && bare(s) == bare(shape) => Some(3),
            _ => None,
        }
    }
}

/// A shape name without its `part-shape:` prefix.
fn bare(shape: &str) -> &str {
    shape.strip_prefix("part-shape:").unwrap_or(shape)
}

impl FormGenome {
    /// The levels of linkage group `group`: at least one.
    pub fn levels_of(&self, group: &str) -> u8 {
        self.levels.get(group).copied().unwrap_or(1).max(1)
    }

    /// Whether the genome is one `world` admits: its schema is the
    /// catalogue's and its print the schema's, its grammar this build's,
    /// every template value and every member's extreme inside its gene's
    /// range, and no kind of part reading more shapes than the world's
    /// budget.
    ///
    /// # Errors
    ///
    /// The first breach found, by name.
    pub fn check(&self, world: &WorldTraits) -> Result<()> {
        let schema = world
            .forms
            .schemas
            .get(&self.schema)
            .ok_or("a form genome of no schema the world holds")?;
        if self.fingerprint != schema.fingerprint() || self.grammar != FORM_GRAMMAR_V2 {
            return Err("a form genome of another schema print or grammar".into());
        }
        if self.genes.len() != schema.genes.len()
            || !(self.steps.is_empty() || self.steps.len() == schema.genes.len())
        {
            return Err("a form genome not aligned with its schema".into());
        }
        let groups: BTreeSet<&Key> = schema.genes.iter().map(|g| &g.linkage).collect();
        if self
            .levels
            .iter()
            .any(|(k, n)| !groups.contains(k) || *n == 0)
        {
            return Err("form levels on no linkage group, or none".into());
        }
        for (i, g) in schema.genes.iter().enumerate() {
            let (value, half) = (i64::from(self.genes[i]), i64::from(self.step(i)));
            let reach = half * (i64::from(self.levels_of(&g.linkage)) - 1);
            let within = |lo: i64, hi: i64| value - reach >= lo && value + reach <= hi;
            let sound = half >= 0
                && match &g.kind {
                    GeneKind::Scalar { min, max } => within(i64::from(*min), i64::from(*max)),
                    GeneKind::Count { min, max } => within(i64::from(*min), i64::from(*max)),
                    GeneKind::Turn => (0..i64::from(GENE_UNIT)).contains(&value),
                    GeneKind::Choice(of) => half == 0 && (0..of.len() as i64).contains(&value),
                    GeneKind::Flag => half == 0 && (0..=1).contains(&value),
                };
            if !sound {
                return Err(format!("form gene {} leaves its range", g.key));
            }
        }
        let budget = u64::from(world.forms.shapes.max(1));
        if self.shapes(schema) > budget {
            return Err("a form genome past the world's budget of shapes".into());
        }
        Ok(())
    }

    /// The half step of gene `i`.
    fn step(&self, i: usize) -> i32 {
        self.steps.get(i).copied().unwrap_or(0)
    }

    /// The most distinct volumes one kind of part takes under this genome:
    /// over every role, tagma and shape the schema scopes by, the product
    /// of the levels of the groups whose form genes that kind reads.
    pub fn shapes(&self, schema: &FormSchema) -> u64 {
        let mut tagmas: BTreeSet<Option<u8>> = BTreeSet::from([None]);
        let mut names: BTreeSet<&str> = BTreeSet::from([""]);
        for g in &schema.genes {
            match &g.scope {
                Scope::Tagma(t) => tagmas.extend([Some(*t)]),
                Scope::Shape(s) => names.extend([s.as_str()]),
                Scope::Body | Scope::Role(_) => {},
            }
        }
        let mut most = 1u64;
        for role in Role::ALL {
            for tagma in &tagmas {
                for name in &names {
                    let groups: BTreeSet<&Key> = schema
                        .genes
                        .iter()
                        .filter(|g| g.stream == Stream::Form)
                        .filter(|g| FormSchema::rank(&g.scope, role, *tagma, name).is_some())
                        .map(|g| &g.linkage)
                        .collect();
                    let product = groups
                        .iter()
                        .fold(1u64, |n, g| n.saturating_mul(u64::from(self.levels_of(g))));
                    most = most.max(product);
                }
            }
        }
        most
    }

    /// Gene `i`'s value in a member drawn `drawn`: the template moved by
    /// the member's level in the gene's group; the template itself for a
    /// member never drawn or a locked group.
    pub fn value(&self, schema: &FormSchema, i: usize, drawn: Option<u64>) -> i32 {
        let (Some(g), Some(template)) = (schema.genes.get(i), self.genes.get(i)) else {
            return 0;
        };
        let levels = i64::from(self.levels_of(&g.linkage));
        let Some(drawn) = drawn.filter(|_| levels > 1) else {
            return *template;
        };
        let l = (crate::draw(drawn, &format!("form:{}", g.linkage), &[]) % levels as u64) as i64;
        let moved = i64::from(*template) + (2 * l + 1 - levels) * i64::from(self.step(i));
        match &g.kind {
            GeneKind::Turn => moved.rem_euclid(i64::from(GENE_UNIT)) as i32,
            GeneKind::Scalar { min, max } => moved.clamp(i64::from(*min), i64::from(*max)) as i32,
            GeneKind::Count { min, max } => moved.clamp(i64::from(*min), i64::from(*max)) as i32,
            GeneKind::Choice(_) | GeneKind::Flag => *template,
        }
    }

    /// The form genes a part of `role`, `tagma` and `shape` reads in a
    /// member drawn `drawn`, widest scope first, as `express` takes them.
    pub fn scoped(
        &self,
        schema: &FormSchema,
        role: Role,
        tagma: Option<u8>,
        shape: &str,
        drawn: Option<u64>,
    ) -> Vec<(Key, i32)> {
        let mut read: Vec<(u8, usize)> = schema
            .genes
            .iter()
            .enumerate()
            .filter(|(_, g)| g.stream == Stream::Form)
            .filter_map(|(i, g)| Some((FormSchema::rank(&g.scope, role, tagma, shape)?, i)))
            .collect();
        read.sort_unstable();
        read.into_iter()
            .map(|(_, i)| (schema.genes[i].key.clone(), self.value(schema, i, drawn)))
            .collect()
    }
}

/// Whether a world's form catalogue and its founding lineages' genomes
/// hold together.
pub(crate) fn validate(world: &WorldTraits, lineages: &BTreeMap<Key, Lineage>) -> Result<()> {
    for schema in world.forms.schemas.values() {
        schema.check()?;
    }
    for lineage in lineages.values() {
        if let Some(genome) = &lineage.form {
            genome.check(world)?;
        }
    }
    Ok(())
}

/// What `express` is given for one part: its role, shape name,
/// half-extents, scoped genes and form seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartForm {
    pub role: Role,
    pub shape: Key,
    pub half: [i32; 3],
    pub genes: Vec<(Key, i32)>,
    pub seed: u64,
}

impl PartForm {
    /// The part's primitives.
    pub fn express(&self) -> isometer_core::form::FormPart {
        isometer_core::form::express(self.role, &self.shape, self.half, &self.genes, self.seed)
    }
}

impl Simulation {
    /// Commits `genome` as `lineage`'s form. Its living members keep their
    /// draws; a cohort never drawn takes one by the world's seed and its
    /// identity, as a policy's adoption gives one.
    pub(crate) fn adopt_form(&mut self, lineage: &str, genome: &FormGenome) -> Result<()> {
        genome.check(&self.genesis.world)?;
        let seed = self.genesis.dynamics_seed();
        let l = self
            .state
            .lineages
            .get_mut(lineage)
            .ok_or("unknown lineage")?;
        l.form = Some(genome.clone());
        for (&first, cohort) in &mut self.state.population.groups {
            let e = &cohort.entity;
            if e.alive && e.lineage == lineage && e.drawn.is_none() {
                cohort.entity_mut().drawn = Some(crate::draw(seed, "policy:expression", &[first]));
            }
        }
        Ok(())
    }

    /// What part `id` of `e` expresses: its role from its half-extents, the
    /// name it declares or its box and place in the tree read (ruling 494),
    /// and the genes its lineage's genome scopes to it in this member. A
    /// lineage with no genome gives none, and the grammar's defaults stand.
    pub fn part_form(&self, e: &Entity, id: PartId) -> Option<PartForm> {
        let part = e.geo(id)?;
        let half = part.half_extent;
        let role = isometer_core::classify(half);
        let shape: Key = match e.declared(id) {
            "" => crate::anatomy::name(e, id).unwrap_or_default().into(),
            declared => declared.into(),
        };
        let genome = self
            .state
            .lineages
            .get(&e.lineage)
            .and_then(|l| l.form.as_ref());
        let schema = genome.and_then(|g| self.genesis.world.forms.schemas.get(&g.schema));
        let (genes, seed) = match (genome, schema) {
            (Some(g), Some(s)) => (
                g.scoped(s, role, part.situs.map(|s| s[0]), &shape, e.drawn),
                g.streams[0],
            ),
            _ => (Vec::new(), 0),
        };
        Some(PartForm {
            role,
            shape,
            half,
            genes,
            seed,
        })
    }
}
