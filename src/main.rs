#![allow(mixed_script_confusables)]

#[macro_use]
extern crate rocket;

mod c_gen;
mod morphism;
mod parser;
mod struct_layout;
mod viz;

use {
    crate::{
        c_gen::morph, morphism::LdmcPrimMorph, parser::morphism_base_parser
    }, ariadne::{Color, Label, Report, ReportKind, Source}, chumsky::chain::Chain, clap::Parser, laddertypes::{morphism::*, AddressingMode, Context, ContextPtr, LayeredContext, Morphism}, parser::morphism_type_parser, rocket::{
        fairing::AdHoc, form::Form, fs::{relative, FileServer},
        response::Redirect,
        serde::json::Json,
        tokio::task::{spawn_blocking, AbortHandle, JoinHandle}, State
    }, serde::{Deserialize, Serialize}, std::{
        collections::HashMap, fs::File, io::Write, path::PathBuf, sync::{Arc, RwLock}
    }, tiny_ansi::TinyAnsi, walkdir::WalkDir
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
    serve: Option<String>,
}

struct LdmcRequestState {
    morphism_search_state: MorphismSearchState,
    morphism_search_data: Vec<MorphismSearchChunk>,
    search_handle: Option<std::thread::JoinHandle<()>>,
    instances: Vec<(String, MorphismInstance<LdmcPrimMorph>)>,
}

struct LdmcState {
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

#[derive(Serialize, Deserialize, FromForm)]
struct MorphRequest {
    morph_decl: String,
    running: bool,
}
#[derive(Serialize, Clone)]
pub struct VizNodeDim {
    width: f64,
    height: f64
}

#[derive(Serialize, Clone, PartialEq)]
pub enum VizExpandInfo {
    CreatesLoop( u64 ),
    Explore
}

#[derive(Serialize, Clone)]
pub struct VizNodeDesc {
    morphname: String,
    weight: u64,
    psi: String,
    sigma: String,
    base: String,
    target_dim: VizNodeDim,
    target: String,
    expand_info: VizExpandInfo,
}

#[derive(Serialize, Clone)]
pub enum VizGraphEdge {
    Expand {
        predId: Option<u64>,
        children: Vec<VizNodeDesc>
    },
    Visit( u64 ),
}

#[derive(Serialize, Clone,PartialEq, Eq, Debug)]
enum SearchResult {
    Searching,
    Failed,
    Aborted,
    Timeout,
    Success
}

impl LdmcRequestState {
    pub fn new() -> Self {
        LdmcRequestState {
            instances: Vec::new(),
            morphism_search_state: MorphismSearchState {
                    result: SearchResult::Searching,
                    aborted: false,
                    morph_decl: String::new(),
                    n_steps: 0,
                    n_chunks: 0,
            },
            morphism_search_data: Vec::new(),
            search_handle: None
        }
    }
}

#[derive(Serialize, Clone)]
pub struct MorphismSearchState {
    aborted: bool,
    result: SearchResult,
    morph_decl: String,
    n_steps: usize,
    n_chunks: usize,
}

#[derive(Serialize, Clone)]
pub struct MorphismSearchChunk {
    edges: Vec<VizGraphEdge>,
}

#[post("/refresh-morphismbase")]
async fn post_refresh_morphbase(state: &State<LdmcState>) {
    load_morphism_base(state);
}

#[get("/morphism-graph/<req>")]
fn get_graph_status(state: &State<LdmcState>, req: usize) -> Result< Json<MorphismSearchState>, String > {
    if let Some(r) = state.requests.read().unwrap().get(&req) {
        Ok(Json(r.read().unwrap().morphism_search_state.clone()))
    } else {
        Err(format!("invalid request id {}", req))
    }
}

#[get("/morphism-graph/<req>/<chunk>")]
fn get_graph_data(state: &State<LdmcState>, req: usize, chunk: usize) -> Result< Json<MorphismSearchChunk>, String > {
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
async fn post_abort(state: &State<LdmcState>, req: usize) -> Redirect {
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
async fn post_generate_morphism(state: &State<LdmcState>, req: Form<MorphRequest>) -> String {

    // set up request
    let mut next_req_id = state.next_req_id.write().unwrap();
    let req_id = *next_req_id;
    *next_req_id += 1;


    eprintln!("create request id {}", req_id);

    let request = Arc::new(RwLock::new(LdmcRequestState::new()));

    {
        let mut reqs = state.requests.write().unwrap();
        let mut next_del_id = state.next_del_id.write().unwrap();
        while reqs.keys().count() > 8 {
            eprintln!("Remove Request {}", next_del_id);
            reqs.remove(&next_del_id);
            *next_del_id += 1;
        }

        reqs.insert(  req_id,  request.clone() );
    }

    let morphism_base = state.morphism_base.clone();
    let ctx = state.ctx.clone();
    let morph_decl = req.morph_decl.clone();

    // todo: abort last morphism of current session before starting a new.

    let search_handle = std::thread::spawn({
        let request = request.clone();
        move || {
            eprintln!("requst thread strarted... try to lock morphism base");
            eprintln!("request {}", morph_decl);

            let morphism_base = morphism_base.read().unwrap().clone();
            let morph_graph = MorphismGraph::new(morphism_base.clone());
            use chumsky::Parser;
            if let Ok((name, src_type, dst_type)) =
                morphism_type_parser(ctx.clone()).parse(morph_decl.as_str())
            {
                let goal = MorphismType {
                    Γ: Vec::new(),
                    bounds: vec![],
                    src_type,
                    dst_type,
                };

                let mut morph_inst : Option<MorphismInstance<LdmcPrimMorph>> = None;

                let Γ = ctx.scope(AddressingMode::StackUp);
                eprintln!("Start search (Γ={})", Γ.get_ctxname());
                let mut i = 0;
                let mut search = GraphSearch::<LdmcPrimMorph>::new(Γ, goal);

                let mut start_idx = 0;

                while !request.read().unwrap().morphism_search_state.aborted && i < 2000 {
                    if i % 100 == 0 {
                        eprintln!("{} nodes", search.history.len());
                        let mut search_data = &mut request.write().unwrap();
                        start_idx = crate::viz::search_pane::update_search_state(start_idx, &mut search_data.morphism_search_data, &search);
                        search_data.morphism_search_state.n_steps = start_idx;
                        search_data.morphism_search_state.n_chunks = search_data.morphism_search_data.len();
                    }
                    i += 1;
                    match search.advance(&morphism_base) {
                        GraphSearchState::Solved(m) => {
                            eprintln!("finished with {} nodes", search.history.len());

                            {
                                let search_state = &mut request.write().unwrap().morphism_search_state;
                                search_state.result = SearchResult::Success;
                            }
                            {
                                let mut search_data = &mut request.write().unwrap();
                                start_idx = crate::viz::search_pane::update_search_state(start_idx, &mut search_data.morphism_search_data, &search);
                                search_data.morphism_search_state.n_steps = start_idx;
                                search_data.morphism_search_state.n_chunks = search_data.morphism_search_data.len();
                            }

                            morph_inst = Some(m);
                            break;
                        }
                        GraphSearchState::Continue => {
                            continue;
                        }
                        GraphSearchState::Err(err) => {
                            eprintln!("Graph search failed.");
                            let search_state = &mut request.write().unwrap().morphism_search_state;
                            search_state.result = SearchResult::Failed;
                            //return (Err(err), search);
                            break;
                        }
                    }
                }

                if request.read().unwrap().morphism_search_state.result == SearchResult::Searching {
                    let search_state = &mut request.write().unwrap().morphism_search_state;
                    search_state.result = SearchResult::Timeout;
                }

                {
                    // update final search state
                    let mut search_data = &mut request.write().unwrap();
                    start_idx = crate::viz::search_pane::update_search_state(start_idx, &mut search_data.morphism_search_data, &search);
                    search_data.morphism_search_state.n_steps = start_idx;
                    search_data.morphism_search_state.n_chunks = search_data.morphism_search_data.len();
                }

                match morph_inst {
                    Some(morph_inst) => {
                        //eprintln!("===========");
                        //eprintln!("{}", morph_inst.pretty(&ctx));
                        //eprintln!("===========");

                        //viz.add_module(name.clone());
                        //viz.add_morph_inst(name.clone(), morph_inst.clone(), state.ctx.clone());

                        request
                            .write()
                            .unwrap()
                            .instances
                            .push((name.clone(), morph_inst));
                    }
                    None => {
                        //let mut search_state = search_state.write().unwrap();
                        //search_state.result = SearchResult::Failed;
                        eprintln!("No morphism found");
                    }
                }

                let search_name = format!("search-{}", name);
                //viz.add_module(search_name.clone());
                //viz.add_search_graph(ctx.clone(), search_name, &search);
            }
        }
    });

    request.write().unwrap().search_handle = Some(search_handle);

    format!("{}", req_id)
}

/*
async fn output_html(

) -> &'static str {
    let state = request.rocket().state::<LdmcState>();
    if let Some(html_path) = state.args.html {
        let html_src = viz.into_html(&mut ctx, vec![
            PathBuf::from_str("file:///home/micha/projects/syntaxAlchemist/ldmc/example-layout.csv").unwrap()
        ]);
        let mut output = std::fs::File::create(html_path).expect("couldnt open file");
        write!(output, "{}", html_src);
        "Ok"
    } else {
        "Missing output arg!"
    }
}
*/

#[get("/get-code/<req>")]
async fn output_library(state: &State<LdmcState>, req: usize) -> String {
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



async fn load_morphism_base(state: &LdmcState) {
    let mut mb = state.morphism_base.write().unwrap();
    *mb = MorphismBase::<LdmcPrimMorph>::new(state.ctx.clone());

    // 1. load morphism base
    let mut mb_paths = state.args.morphism_base.clone();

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
    //let mut viz = viz::Visualization::new();
    //let mut morphbase_pane = MorphbaseVisualizationPane::new(mb_paths.len());
    //
    let mut mbc = state.morphbase_cache.write().unwrap();

    for mb_path in mb_paths {
        let modname = mb_path.file_stem().unwrap().to_str().unwrap().to_string();
        //viz.add_module(modname.clone());
        //morphbase_pane.add_module(modname.clone());

        let src = std::fs::read_to_string(mb_path.clone()).expect("failed to read morphism base");

        use chumsky::Parser;
        let result = morphism_base_parser(state.ctx.clone()).parse(src.clone());
        match result {
            Ok((includes, morphisms)) => {
                eprintln!("[{}] parse ok.", mb_path.to_str().unwrap().bright_yellow());

                let include_idx = mbc.include_blocks.len();

                let mut includes_prefixed = format!("/* from `{}` */", mb_path.display());
                includes_prefixed.push_str(&includes);
                mbc.include_blocks.push(includes_prefixed);

                for m in morphisms {
                    mbc.include_dependencies.insert(m.get_type(), include_idx);
                    //morphbase_pane.add_morphism( &modname, &m );
                    mb.add_morphism(m);
                }
            }
            Err(errs) => {
                eprintln!("Error in {}:", mb_path.to_str().unwrap().bright_yellow());
                errs.into_iter().for_each(|e| {
                    Report::build(ReportKind::Error, (), e.span().start)
                        .with_message(format!("in {} : {}", mb_path.display(), e.to_string()))
                        .with_label(Label::new(e.span()).with_message(e).with_color(Color::Red))
                        .finish()
                        .print(Source::from(&src))
                        .unwrap()
                });
            }
        }
    }

    eprintln!("done loading");
    //morphbase_pane.build_svg(&mut ctx);
    //viz.add_pane( morphbase_pane );
}

#[post("/cancel")]
async fn post_cancel(state: &State<LdmcState>) -> Redirect {

    if let Some(handle) =  state.search_handle.write().unwrap().as_mut() {
        eprintln!("abort previous search...");
        let morphism_search_state_ptr = state.morphism_search_state.clone();
        morphism_search_state_ptr.read().unwrap().write().unwrap().aborted = true;
        morphism_search_state_ptr.read().unwrap().write().unwrap().result = SearchResult::Aborted;
    }

    Redirect::to(uri!("/"))
}

#[post("/request-morphism", data = "<req>")]
async fn generate_morphism(state: &State<LdmcState>, req: Form<MorphRequest>) -> Redirect {
    let morphism_base = state.morphism_base.clone();
    let ctx = state.ctx.clone();
    let instances = state.instances.clone();
    let morph_decl = req.morph_decl.clone();
    let morphism_search_state_ptr = state.morphism_search_state.clone();

    if let Some(handle) =  state.search_handle.write().unwrap().as_mut() {
        eprintln!("abort previous search...");
        morphism_search_state_ptr.read().unwrap().write().unwrap().aborted = true;
    }

    let search_handle = spawn_blocking({
        move || {
            let morphism_base = morphism_base.write().unwrap();

            eprintln!("request {}", morph_decl);

            let mut morph_graph = MorphismGraph::new(morphism_base.clone());
            use chumsky::Parser;
            if let Ok((name, src_type, dst_type)) =
                morphism_type_parser(ctx.clone()).parse(morph_decl.as_str())
            {
                let goal = MorphismType {
                    Γ: Vec::new(),
                    bounds: vec![],
                    src_type,
                    dst_type,
                };
                instances.write().unwrap().clear();

                let search_state = Arc::new(RwLock::new(
                    MorphismSearchState {
                        result: SearchResult::Searching,
                        aborted: false,
                        morph_decl: morph_decl.clone(),
                        edges: Vec::new()
                    }));

                // share new search state with LdmcContext
                *morphism_search_state_ptr.write().unwrap() = search_state.clone();

                let mut morph_inst : Option<MorphismInstance<LdmcPrimMorph>> = None;

                let Γ = morphism_base.ctx().scope(AddressingMode::StackUp);
                eprintln!("Start search (Γ={})", Γ.get_ctxname());
                let mut i = 0;
                let mut search = GraphSearch::<LdmcPrimMorph>::new(Γ, goal);

                while !search_state.read().unwrap().aborted {
                    if i % 100 == 0 {
                        eprintln!("{} nodes", search.history.len());

                        let mut search_state = search_state.write().unwrap();

                        search_state.edges.clear();
                        crate::viz::search_pane::update_search_state(&mut search_state, &search);
                    }
                    i += 1;
                    match search.advance(&morphism_base) {
                        GraphSearchState::Solved(m) => {
                            eprintln!("finished with {} nodes", search.history.len());

                            let mut search_state = search_state.write().unwrap();

                            search_state.result = SearchResult::Success;
                            search_state.edges.clear();
                            crate::viz::search_pane::update_search_state(&mut search_state, &search);
                            morph_inst = Some(m);
                            break;
                        }
                        GraphSearchState::Continue => {
                            continue;
                        }
                        GraphSearchState::Err(err) => {
                            let mut search_state = search_state.write().unwrap();
                            search_state.result = SearchResult::Failed;
                            eprintln!("Graph search failed.");
                            //return (Err(err), search);
                            break;
                        }
                    }
                }

                match morph_inst {
                    Some(morph_inst) => {
                        eprintln!("===========");
                        eprintln!("{}", morph_inst.pretty(&ctx));
                        eprintln!("===========");

                        //viz.add_module(name.clone());
                        //viz.add_morph_inst(name.clone(), morph_inst.clone(), state.ctx.clone());

                        instances
                            .write()
                            .unwrap()
                            .push((name.clone(), morph_inst));
                    }
                    None => {
                        //let mut search_state = search_state.write().unwrap();
                        //search_state.result = SearchResult::Failed;
                        eprintln!("No morphism found");
                    }
                }

                let search_name = format!("search-{}", name);
                //viz.add_module(search_name.clone());
                //viz.add_search_graph(ctx.clone(), search_name, &search);
            }
        }
    });

    *state.search_handle.write().unwrap() = Some(search_handle);

    Redirect::to(uri!("/"))
}

/*
async fn output_html(

) -> &'static str {
    let state = request.rocket().state::<LdmcState>();
    if let Some(html_path) = state.args.html {
        let html_src = viz.into_html(&mut ctx, vec![
            PathBuf::from_str("file:///home/micha/projects/syntaxAlchemist/ldmc/example-layout.csv").unwrap()
        ]);
        let mut output = std::fs::File::create(html_path).expect("couldnt open file");
        write!(output, "{}", html_src);
        "Ok"
    } else {
        "Missing output arg!"
    }
}
*/

#[get("/get-code")]
async fn output_library(state: &State<LdmcState>) -> String {
    let mbc = state.morphbase_cache.read().unwrap();
    let instances = state.instances.read().unwrap().clone();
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
        String::from(c_source)
    } else {
        eprintln!("No instances");
        String::from("no instances")
    }
}

#[launch]
async fn rocket() -> _ {
    let ctx = Context::new();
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
    //rocket::execute(load_morphism_base(state));
    rocket::build()
        .manage(state)
        .mount(
            "/",
            routes![
                get_graph_status,
                get_graph_data,
                post_refresh_morphbase,
                post_abort,
                post_generate_morphism,
                output_library
            ],
        )
        .mount("/", FileServer::from(relative!("/graph-viewer")))
        .attach(AdHoc::on_liftoff("load morphism base", |rocket| {
            Box::pin(async move {
                eprintln!("load morphism base");
                if let Some(s) = rocket.state::<LdmcState>() {
                    load_morphism_base(&s).await;
                } else {
                    eprintln!("no state");
                }
            })
        }))
}
