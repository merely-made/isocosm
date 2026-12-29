// SPDX-License-Identifier: MPL-2.0
use super::*;

/// These are inherited drawing traits. Install them before developing
/// founders, never when opening an older world's stored lineage catalogue.
pub(crate) fn seed_forms(g:&mut crate::simulation::Genesis) {
    const SCHEMA:&str="form:founder";
    let gene=|key:&str,min,max,scope|GeneDef{
        key:key.into(),linkage:key.into(),stream:Stream::Form,scope,
        kind:GeneKind::Scalar{min,max},sigma:40
    };
    let schema=FormSchema{genes:vec![
        gene("form:girth",3072,4096,Scope::Body),
        gene("form:taper",-1536,2304,Scope::Role(Role::Limb)),
        gene("form:lens",2048,4096,Scope::Role(Role::Sensor)),
        gene("form:bend",-1024,1024,Scope::Role(Role::Limb)),
        gene("form:ear.width",1536,4096,Scope::Shape("ear".into())),
    ]};
    for (key,lineage) in &mut g.lineages {
        // Stable across map ordering and changes to other lineages.
        let salt=key.bytes().fold(0u64,|a,b|a.wrapping_mul(257).wrapping_add(u64::from(b)));
        let mut genome=schema.template(SCHEMA,["form","colour","pattern","motion"].map(|channel|crate::draw(g.seed,channel,&[salt])));
        for (i,gene) in schema.genes.iter().enumerate(){
            if let GeneKind::Scalar{min,max}=gene.kind{
                genome.genes[i]=min+(crate::draw(g.seed,&gene.key,&[salt])%(max-min+1) as u64) as i32;
            }
        }
        lineage.form=Some(genome);
    }
    g.world.forms.shapes=8;
    g.world.forms.schemas.insert(SCHEMA.into(),schema);
}
