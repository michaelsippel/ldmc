
use {
    crate::{
        LdmcState, c_gen::morph, morphism::LdmcPrimMorph, parser::{source_iter::{SourceChars, SourceIter}, *}
    },
    laddertypes::{AddressingMode, LayeredContext, morphism::*},
    serde::{Deserialize, Serialize},
    std::sync::{Arc, RwLock},
    tiny_diagnostics::{input_source::InputSource, print_diagnostic},
};

#[derive(Serialize, Deserialize, FromForm)]
pub struct MorphRequestForm {
    pub morph_decl: String,
}

#[derive(Serialize, Clone)]
pub struct VizNodeDim {
    pub width: f64,
    pub height: f64
}

#[derive(Serialize, Clone, PartialEq)]
pub enum VizExpandInfo {
    CreatesLoop( u64 ),
    Explore
}

#[derive(Serialize, Clone)]
pub struct VizNodeDesc {
    pub morphname: String,
    pub weight: u64,
    pub psi: String,
    pub sigma: String,
    pub base: String,
    pub target_dim: VizNodeDim,
    pub target: String,
    pub expand_info: VizExpandInfo,
    pub ctx_info: String,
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
pub enum SearchResult {
    Searching,
    Failed,
    Aborted,
    Timeout,
    Success
}

#[derive(Serialize, Clone)]
pub struct MorphismSearchChunk {
    pub edges: Vec<VizGraphEdge>,
}

#[derive(Serialize, Clone)]
pub struct MorphismSearchState {
    pub aborted: bool,
    pub result: SearchResult,
    pub morph_decl: String,
    pub n_steps: usize,
    pub n_chunks: usize,
}

pub struct LdmcRequestState {
    pub morphism_search_state: MorphismSearchState,
    pub morphism_search_data: Vec<MorphismSearchChunk>,
    pub search_handle: Option<std::thread::JoinHandle<()>>,
    pub instances: Vec<(String, MorphismInstance<LdmcPrimMorph>)>,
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

impl LdmcState {
    pub fn add_request( &self, morph_decl: String, search_limit: Option<u64> ) -> usize {

        //
        // 1. Set up request

        let mut next_req_id = self.next_req_id.write().unwrap();
        let req_id = *next_req_id;
        *next_req_id += 1;

       ///eprintln!("\n——————————\n\tRequest {}", req_id);

        let request = Arc::new(RwLock::new(LdmcRequestState::new()));
        {
            let mut reqs = self.requests.write().unwrap();
            reqs.insert( req_id,  request.clone() );
        }

        //
        // 2. Start computation thread

        let search_handle = std::thread::spawn({
            let morphism_base = self.morphism_base.clone();
            let ctx = self.ctx.clone();
            let request = request.clone();

            move || {
                let morphism_base = morphism_base.read().unwrap().clone();
                let morph_graph = MorphismGraph::new(morphism_base.clone());

                let mut parse_info = Vec::new();
                let morph_decl_src = tiny_diagnostics::input_source::StringSource{ name: "Morphism Request".into(), text: &morph_decl };

                let ctx = ctx.scope(&"request".into(), AddressingMode::StackUp);

                let mut src = SourceChars{
                    source: Arc::new(RwLock::new(SourceIter {
                        chars: morph_decl.chars(),
                        position: 0,
                    }))
                };

                match ctx.clone().parse_request( src, &mut parse_info ) {
                    Ok( MorphismRequest{ morph_name, morph_type } ) => {

                        eprintln!("");
                        for i in parse_info {
                            print_diagnostic(&morph_decl_src, i.char_range, &format!("{:?}", i.info));
                        }


                        let search_name = format!("search-{}", morph_name);
                        let mut morph_inst : Option<MorphismInstance<LdmcPrimMorph>> = None;

                        let Γ = ctx.scope(&format!("Request {}", req_id), AddressingMode::StackUp);
                        eprintln!("Start search (Γ={})", Γ.get_ctxname());
                        let mut i = 0;
                        let mut search = GraphSearch::<LdmcPrimMorph>::new(Γ, morph_type);

                        let mut start_idx = 0;

                        while !request.read().unwrap().morphism_search_state.aborted && i < search_limit.unwrap_or(u64::MAX) {

                            if i % 50 == 0 {
                                eprint!("\r{} {} nodes ... ",
                                    match (i/50) % 7 {
                                        0 => "☱", /* Lake */
                                        1 => "☲", /* Fire */
                                        2 => "☳", /* Thunder */
                                        3 => "☴", /* Wind */
                                        4 => "☵", /* Water */
                                        5 => "☶", /* Mountain */
                                        6 => "☷", /* Earth */
                                        _ => ""
                                    },
                                    search.history.len());
                            }

                            if i % 100 == 0 {
                                //print!("\rticking: {:.0}s", …); io::stdout().flush();
                                //
                                let mut search_data = &mut request.write().unwrap();
                                start_idx = crate::viz::search_pane::update_search_state(start_idx, &mut search_data.morphism_search_data, &search);
                                search_data.morphism_search_state.n_steps = start_idx;
                                search_data.morphism_search_state.n_chunks = search_data.morphism_search_data.len();
                            }
                            i += 1;
                            match search.advance(&morphism_base) {
                                GraphSearchState::Solved(m) => {
                                    eprintln!("\r☰ finished with {} nodes", search.history.len());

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
                                    eprintln!("\r☠ Graph search failed.");
                                    let search_state = &mut request.write().unwrap().morphism_search_state;
                                    search_state.result = SearchResult::Failed;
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
                                request
                                    .write()
                                    .unwrap()
                                    .instances
                                    .push((morph_name.clone(), morph_inst));
                            }
                            None => {
                                //let mut search_state = search_state.write().unwrap();
                                //search_state.result = SearchResult::Failed;
                                eprintln!("No morphism found");
                            }
                        }
                    }
                    Err((region, parse_error)) => {
                        // todo: report syntax error to WebView
                        // (via morphism_search_state)
                        //
                        print_diagnostic(&morph_decl_src, region, &format!("{:?}", parse_error));
                    }
                }
            }
        });

        request.write().unwrap().search_handle = Some(search_handle);
        req_id
    }
}
