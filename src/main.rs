#![allow(mixed_script_confusables)]

#[macro_use]
extern crate rocket;

mod c_gen;
mod morphism;
mod parser;
mod struct_layout;
mod viz;

mod request;
mod server;

#[cfg(test)]
mod test;

use {
    crate::{
        morphism::LdmcPrimMorph, parser::{ParseMorphismBase, ParseMorphismType, source_iter::{SourceChars, SourceIter}}, request::*
    }, clap::Parser, laddertypes::{Context, ContextPtr, LayeredContext, morphism::*}, rocket::fs::{FileServer, relative}, std::{
        collections::HashMap,
        io::Write,
        path::PathBuf,
        sync::{Arc, RwLock}
    }, tiny_diagnostics::{input_source::{FileSource, InputSource, StringSource}, print_diagnostic}, walkdir::WalkDir
};

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'b', long)]
    morphism_base: Vec<PathBuf>,

    #[arg(short = 'm', long = "morph")]
    morphisms: Vec<String>,

    #[arg(short = 'o', long)]
    output: Option<PathBuf>,

    #[arg(long)]
    html: Option<PathBuf>,

    #[arg(long)]
    serve: Option<u16>,
}

pub struct LdmcState {
    args: Args,
    ctx: ContextPtr,
    morphism_base: Arc<RwLock<MorphismBase<LdmcPrimMorph>>>,
    morphbase_cache: Arc<RwLock<MorphBaseCache>>,
    requests: Arc<RwLock< HashMap< usize, Arc<RwLock< LdmcRequestState >> > >>,
    next_req_id: Arc<RwLock< usize >>,
    next_del_id: Arc<RwLock< usize >>,
}

struct MorphBaseCache {
    include_blocks: Vec<String>,
    include_dependencies: HashMap<MorphismType, usize>,
}

impl LdmcState {
    async fn load_morphism_base(&self) {
        let mut mb = self.morphism_base.write().unwrap();
        *mb = MorphismBase::<LdmcPrimMorph>::new(self.ctx.clone());

        // 1. load morphism base
        let mut mb_paths = self.args.morphism_base.clone();

        // 1.1. pfade ermitteln
        let env_var = "MORPHISM_BASE";
        let suffix = "morphism-base";

        match std::env::var(env_var) {
            Ok(path_str) => {
                let path = std::path::Path::new(&path_str);
                if path.is_dir() {
                    for entry in WalkDir::new(path)
                        .into_iter()
                        .filter_map(Result::ok)
                        .filter(|e| {
                            e.path().is_file()
                                && e.path().extension().map_or(false, |ext| ext == suffix)
                        })
                    {
                        mb_paths.push(entry.path().into());
                    }
                } else {
                    eprintln!("morphism-base path is not a directory: {:?}", path);
                }
            }
            Err(e) => {
                eprintln!("failed to read environment variable {}: {}", env_var, e);
            }
        }

        // 1.2. read files
        let mut mbc = self.morphbase_cache.write().unwrap();

        let module_count = mb_paths.len();
        let mut modules_loaded = Vec::new();
        let mut failed_modules = Vec::new();

        for mb_path in mb_paths {
            let modname = mb_path.file_stem().unwrap().to_str().unwrap().to_string();
            //eprintln!("read {}", modname);

            let input_src = FileSource {
                path: mb_path.to_str().unwrap().to_string(),
            };
            let mut info = Vec::new();

            let mut src = SourceChars {
                source: Arc::new(RwLock::new(SourceIter {
                    chars: input_src.chars(),
                    position: 0,
                }))
            };

            let mut c = self.ctx.clone();
            let result = c.parse_morphbase(&mut src, &mut info);

            for i in info {
                match i.info {
                    parser::ParseInfoType::LadderTypeInfo(laddertypes::parser::ParseInfoType::UnknownTypeName(_)) => {},
                    _ => {
                        print_diagnostic(&input_src, i.char_range, &format!("{:?}", i.info));
                    }
                }
            }

            match result {
                Ok(module) => {
                    modules_loaded.push(modname);

                    let include_idx = mbc.include_blocks.len();

                    let mut includes_prefixed = format!("/* from `{}` */", mb_path.display());
                    for i in module.headers.iter() {
                        includes_prefixed.push_str(&i.0);
                    }
                    mbc.include_blocks.push(includes_prefixed);

                    for m in module.morph_defs {
                        let mt = m.morph_type.into_morphism_type().unwrap();
                        mbc.include_dependencies.insert(mt.clone(), include_idx);

                        // todo check for duplicate symbols
                        mb.add_morphism(LdmcPrimMorph { symbol: m.morph_name, ty: mt, c_source: m.source });
                    }
                },
                Err((region, err)) => {
                    print_diagnostic(&input_src, region, &format!("{:?}", err));
                    failed_modules.push(modname);
                },
            }

        }
        eprintln!("Loaded {} of {module_count} morphism-base modules: {:?}", modules_loaded.len(), modules_loaded);
        if failed_modules.len() > 0 {
            eprintln!("Failed to load {:?}", failed_modules);
        }
    }
}

#[launch]
async fn rocket() -> _ {
    let mut ctx = Context::new();

    let state = LdmcState {
        args: Args::parse(),
        ctx: ctx.clone(),
        morphism_base: Arc::new(RwLock::new(MorphismBase::new(ctx))),
        morphbase_cache: Arc::new(RwLock::new(MorphBaseCache {
            include_blocks: Vec::new(),
            include_dependencies: HashMap::new(),
        })),
        requests: Arc::new(RwLock::new(HashMap::new())),
        next_req_id: Arc::new(RwLock::new(1)),
        next_del_id: Arc::new(RwLock::new(1)),
    };

    {
        state.load_morphism_base().await;

        // CLI requests
        for m in state.args.morphisms.iter() {
            let _req_id = state.add_request( m.clone(), Some(100000) );
        }

        let mut instances = Vec::new();

        for (_req_id, req) in state.requests.read().unwrap().iter() {
            {
                let mut r = req.write().unwrap();
                if let Some(h) = r.search_handle.take() {
                    drop(r);
                    h.join().expect("");
                }
            }
            instances.append(&mut req.write().unwrap().instances);
        }

        let mbc = state.morphbase_cache.read().unwrap();

        if instances.len() > 0 {
            let c_source = crate::c_gen::gen_lib::generate_lib(
                &state.ctx,
                mbc.include_blocks.clone(),
                mbc.include_dependencies.clone(),
                instances,
            )
            .expect("failed to generate library");

            if let Some(out_path) = state.args.output.as_ref() {
                let mut file = std::fs::File::create(out_path).expect("failed to open output file");
                file.write_all(c_source.as_bytes())
                    .expect("failed to write output file");
            } else {
                println!("{}", c_source);
            }
        }
    }

    if let Some(port) = state.args.serve.clone() {
        rocket::build()
            .manage(state)
            .configure(rocket::Config::figment().merge(("port", port )))
            .mount(
                "/",
                routes![
                    server::get_graph_status,
                    server::get_graph_data,
                    server::post_refresh_morphbase,
                    server::post_abort,
                    server::post_generate_morphism,
                    server::output_library
                ],
            )
            .mount("/", FileServer::from(relative!("/graph-viewer")))
    } else {
        std::process::exit(0);
    }
}
