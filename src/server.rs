
use {
    crate::{
        c_gen::morph, morphism::LdmcPrimMorph, parser::morphism_base_parser, request::*,
        LdmcState
    },
    ariadne::{Color, Label, Report, ReportKind, Source},
    chumsky::chain::Chain,
    clap::Parser, laddertypes::{morphism::*, AddressingMode, Context, ContextPtr, LayeredContext, Morphism},
    rocket::{
        fairing::AdHoc, form::Form, fs::{relative, FileServer},
        response::Redirect,
        serde::json::Json,
        tokio::task::{spawn_blocking, AbortHandle, JoinHandle}, State,
    },
    serde::{Deserialize, Serialize},
    std::{
        collections::HashMap, fs::File, io::Write, path::PathBuf, sync::{Arc, RwLock}
    }, tiny_ansi::TinyAnsi, walkdir::WalkDir
};

#[post("/refresh-morphismbase")]
pub async fn post_refresh_morphbase(state: &State<LdmcState>) {
    state.load_morphism_base();
}

#[get("/morphism-graph/<req>")]
pub fn get_graph_status(state: &State<LdmcState>, req: usize) -> Result< Json<MorphismSearchState>, String > {
    if let Some(r) = state.requests.read().unwrap().get(&req) {
        Ok(Json(r.read().unwrap().morphism_search_state.clone()))
    } else {
        Err(format!("invalid request id {}", req))
    }
}

#[get("/morphism-graph/<req>/<chunk>")]
pub fn get_graph_data(state: &State<LdmcState>, req: usize, chunk: usize) -> Result< Json<MorphismSearchChunk>, String > {
    if let Some(r) = state.requests.read().unwrap().get(&req) {
        let data = &r.read().unwrap().morphism_search_data;
        if chunk < data.len() {
            Ok(Json(data[chunk].clone()))
        } else {
            Err(format!("invalid chunk {}", chunk))
        }
    } else {
        Err(format!("invalid request id {}", req))
    }
}

#[post("/abort/<req>")]
pub async fn post_abort(state: &State<LdmcState>, req: usize) -> Redirect {
    if let Some(r) = state.requests.read().unwrap().get(&req) {
        eprintln!("abort request {}...", req);
            {
            let morphism_search_state = &mut r.write().unwrap().morphism_search_state;

            if morphism_search_state.result == SearchResult::Searching {
                morphism_search_state.aborted = true;
                morphism_search_state.result = SearchResult::Aborted;
            }
        }

        eprintln!("All requests:\n======");
        for (id,s) in state.requests.read().unwrap().iter() {
            let s = &s.read().unwrap().morphism_search_state;
            eprintln!("{} | {:?} | {} |", id,
                s.result,
                s.morph_decl
            );
        }
        eprintln!("==============");

    } else {
        eprintln!("invalid request id {}", req);
    }

    Redirect::to(uri!("/"))
}

#[post("/request-morphism", data = "<req>")]
pub async fn post_generate_morphism(state: &State<LdmcState>, req: Form<MorphRequestForm>) -> String {

    // todo: abort last morphism of current session before starting a new one.
    // (but we dont have sessions currently)

    {
        // cleanup old requests
        let mut reqs = state.requests.write().unwrap();
        let mut next_del_id = state.next_del_id.write().unwrap();
        while reqs.keys().count() > 8 {
            eprintln!("Remove Request {}", next_del_id);
            reqs.remove(&next_del_id);
            *next_del_id += 1;
        }
    }

    let req_id = state.add_request( req.morph_decl.clone(), Some(10000) );
    format!("{}", req_id)
}

#[get("/get-code/<req>")]
pub async fn output_library(state: &State<LdmcState>, req: usize) -> String {
    let mbc = state.morphbase_cache.read().unwrap();

    if let Some(request) = state.requests.read().unwrap().get(&req) {
        let mut r = request.write().unwrap();

        if r.instances.len() > 0 {
            let c_source = crate::c_gen::gen_lib::generate_lib(
                &state.ctx,
                mbc.include_blocks.clone(),
                mbc.include_dependencies.clone(),
                r.instances.clone(),
            )
            .expect("failed to generate library");
/*
            if let Some(out_path) = state.args.output.as_ref() {
                let mut file = std::fs::File::create(out_path).expect("failed to open output file");
                file.write_all(c_source.as_bytes())
                    .expect("failed to write output file");
            } else {
                //println!("{}", c_source);
            }
            */
            String::from(c_source.replace("<", "&lt;").replace(">", "&gt;"))
        } else {
            eprintln!("No instances");
            String::from("no instances")
        }
    } else {
        format!("invalid request id {}", req)
    }
}
