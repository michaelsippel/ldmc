use std::collections::HashMap;
use std::f32::consts::TAU;
use std::ops::Deref;

use laddertypes::search_node::SearchNodeExt;
use laddertypes::{unparser::*, AddressingMode, Context, ContextPtr, EnumVariant, ExpandInfo, GraphSearch, HashMapSubst, LayeredContext, Morphism, MorphismInstance, StructMember, TypeDict, TypeTerm};

use crate::morphism::LdmcPrimMorph;
use crate::viz::{type_to_svg, unparse_type_to_svg};
use crate::{LdmcState, request::*};


pub fn update_search_state(
    start_idx : usize,
    search_data: &mut Vec< MorphismSearchChunk >,
    search: &GraphSearch<LdmcPrimMorph>
) ->usize {
    let mut chunk = search_data.pop().unwrap_or(MorphismSearchChunk{edges:Vec::new()}).edges;
    if start_idx == 0 && chunk.len() == 0 {
        let (target_dim, target) = unparse_type_to_svg(&mut search.Γ.clone(), &search.goal.src_type);
        chunk.push(
            VizGraphEdge::Expand {
                predId: None,
                children: vec![
                    VizNodeDesc {
                        morphname: "".into(),
                        weight: 0,
                        psi: "".into(),
                        sigma: "".into(),
                        base: String::from("A"),
                        target_dim,
                        target,
                        expand_info: VizExpandInfo::Explore,
                        ctx_info: search.Γ.pretty_html()
                    }
                ]
            }
        );
    }

    for i in start_idx .. search.history.len() {
        let entry = &search.history[i];

        if chunk.len() >= 15 {
            search_data.push(MorphismSearchChunk { edges: chunk });
            chunk = Vec::new();
        }

        match entry {
            laddertypes::GraphHistEntry::Expand { parent, children } => {
                let mut predId = {
                    let parent = parent.0.read().unwrap();
                    Some(parent.id)
                };

                let mut expansion = Vec::new();

                for (expand_info, node) in children.iter() {
                    let n = node.0.read().unwrap();

                    let mut σ_str = String::new();

                    if n.ctx.0.read().unwrap().σ.len() > 0 {
                        σ_str.push_str("σ = {");

                        for (v,t) in n.ctx.0.read().unwrap().σ.iter() {
                            let (dim,s) = unparse_type_to_svg(&mut n.ctx.clone(), &t);
                            σ_str.push_str(&format!("{} -> {}",
                                n.ctx.get_varname(*v).unwrap_or("??".into()),
                                s));
                        }

                        σ_str.push_str("}");
                    }

                    let ψ_str =
                        if n.ψ.is_empty() {
                            String::new()
                        } else {
                            let mut ψ = n.ψ.clone();
                            ψ.apply_subst(&n.ctx);
                            let (dim,s) = unparse_type_to_svg(&mut n.ctx.clone(), &ψ);
                            s
                        };

                    //let node_id = format!("{}-{}", self.nameprefix, n.id);
                    //let mut subnames = Vec::new();

                    let label =match &n.step {
                        laddertypes::search_node::Step::Id { τ } => "<text>Id</text>".into(),
                        laddertypes::search_node::Step::Prim { σs, m } => {
                            m.symbol.clone()
                        },
                        laddertypes::search_node::Step::MapSeq { seq_repr, item } => {
                            "MapSeq".into()
                        },
                        laddertypes::search_node::Step::MapStruct { struct_repr, members } => {
                            "MapProd".into()
                        },
                        laddertypes::search_node::Step::MapEnum { enum_repr, variants } => {
                            "MapSum".into()
                        }
                    };

                    let mut type_str = String::new();

                    //type_str.push_str(&unparse_type_to_svg(&mut n.ctx.clone(), &n.ψ.clone().apply_subst(&n.ctx).clone()));
                    let (dim,s) = unparse_type_to_svg(&mut n.ctx.clone(), &node.0.read().unwrap().ty.dst_type.clone().apply_subst(&n.ctx).clone());
                    type_str.push_str(&s);

                    expansion.push(
                        VizNodeDesc {
                            morphname: label,
                            weight: node.0.get_weight() + node.0.est_remain(&search.goal),
                            psi: ψ_str,
                            sigma: σ_str,
                            base: String::from("A"),
                            target_dim: dim,
                            target: type_str,
                            expand_info: match expand_info {
                                ExpandInfo::CreatesLoop(id) => VizExpandInfo::CreatesLoop(*id),
                                ExpandInfo::Explore => VizExpandInfo::Explore,
                            },
                            ctx_info: n.ctx.pretty_html(),
                        }
                    )
                }
                chunk.push(
                    VizGraphEdge::Expand { predId,
                        children: expansion
                    }
                );
            },
            laddertypes::GraphHistEntry::Visit(search_node_ptr) => {
                chunk.push(
                    VizGraphEdge::Visit(search_node_ptr.0.read().unwrap().id)
                );

                let n = search_node_ptr.0.read().unwrap();
                match &n.step {
                    laddertypes::search_node::Step::Id { τ } => {

                    },
                    laddertypes::search_node::Step::Prim { σs, m } => {

                    },
                    laddertypes::search_node::Step::MapSeq { seq_repr, item } => {
                      //  update_search_state(search_state, &item);
                    },
                    laddertypes::search_node::Step::MapStruct { struct_repr, members } => {
                        //for m in members.iter() {
                           // update_search_state(search_state, &members[0].1);
                            //}
                    },
                    laddertypes::search_node::Step::MapEnum { enum_repr, variants } => {

                    },
                }
            },
        }
    }

    if chunk.len() > 0 {
        search_data.push(MorphismSearchChunk { edges: chunk });
    }

    search.history.len()
}

