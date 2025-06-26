#![allow(mixed_script_confusables)]

mod morphism;
mod parser;
mod c_gen;
mod struct_layout;
mod viz;

use {
    crate::{
        morphism::LdmcPrimMorph,
        parser::morphism_base_parser,
        viz::{Visualization, MorphbaseVisualizationPane},
    },
    ariadne::{Color, Label, Report, ReportKind, Source}, clap::Parser, laddertypes::{
        morphism::MorphismType, BimapTypeDict, Morphism
    },
    parser::morphism_type_parser, std::{io::Write, path::PathBuf, str::FromStr, sync::{Arc, RwLock}},
    tiny_ansi::TinyAnsi,
    walkdir::WalkDir,
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short='b', long)]
    morphism_base: Vec<PathBuf>,

    #[arg(short='m', long="morph")]
    morphisms: Vec<String>,

    #[arg(short='o', long)]
    output: Option<PathBuf>,

    #[arg(long)]
    html: Option<PathBuf>
}

fn main() {
    let args = Args::parse();
    let mut ctx = Context::new();
    let mut morphism_base = laddertypes::morphism::base::MorphismBase::<LdmcPrimMorph>::new(ctx.clone());

    // 1. load morphism base
    let mut mb_paths = args.morphism_base;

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
                    .filter(|e|
                        e.path().is_file() &&
                        e.path().extension().map_or(false, |ext| ext == suffix)
                    )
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

    let mut include_blocks = Vec::new();
    let mut include_dependencies = std::collections::HashMap::new();

    let mut viz = viz::Visualization::new();
    let mut morphbase_pane = MorphbaseVisualizationPane::new(mb_paths.len());

    for mb_path in mb_paths {
        let modname = mb_path.file_stem().unwrap().to_str().unwrap().to_string();
        viz.add_module(modname.clone());
        morphbase_pane.add_module(modname.clone());

        let src = std::fs::read_to_string(mb_path.clone()).expect("failed to read morphism base");

        use chumsky::Parser;
        let result = morphism_base_parser(ctx.clone()).parse(src.clone());
        match result {
            Ok((includes, morphisms)) => {
                eprintln!("[{}] parse ok.", mb_path.to_str().unwrap().bright_yellow());

                let include_idx = include_blocks.len();

                let mut includes_prefixed = format!("/* from `{}` */", mb_path.display());
                includes_prefixed.push_str(&includes);
                include_blocks.push(includes_prefixed);

                for m in morphisms {
                    include_dependencies.insert( m.get_type(), include_idx );
                    morphbase_pane.add_morphism( &modname, &m );

                    morphism_base.add_morphism(m);
                }
            }
            Err(errs) => {
                eprintln!("Error in {}:", mb_path.to_str().unwrap().bright_yellow());
                errs.into_iter().for_each(|e| {
                        Report::build(ReportKind::Error, (), e.span().start)
                            .with_message(format!("in {} : {}", mb_path.display(), e.to_string()))
                            .with_label(
                                Label::new(e.span())
                                    .with_message(e)
                                    .with_color(Color::Red),
                            )
                            .finish()
                            .print(Source::from(&src))
                            .unwrap()
                        });
            }
        }
    }

    eprintln!("done loading");
    morphbase_pane.build_svg(&mut type_dict);
    viz.add_pane( morphbase_pane );

    // 2. Generate Morphisms
    let mut instances = Vec::new();
    let mut morph_graph = MorphismGraph::new(morphism_base);
    for morph_decl in args.morphisms.iter() {
        use chumsky::Parser;
        if let Ok((name, src_type, dst_type)) = morphism_type_parser(ctx.clone()).parse(morph_decl.as_str()) {
            let ty = MorphismType{ Γ: Vec::new(), bounds: vec![], src_type, dst_type };
            let (morph_inst,search) = morph_graph.search( ty );

            if let Ok(morph_inst) = morph_inst {
                eprintln!("===========");
                eprintln!("{}", morph_inst.pretty(&ctx));
                eprintln!("===========");

                viz.add_module(name.clone());
                viz.add_morph_inst(name.clone(), morph_inst.clone(), ctx.clone());

                instances.push( (name.clone(), morph_inst) );
            }

            let search_name = format!("search-{}",name);
            viz.add_module(search_name.clone());
            viz.add_search_graph(ctx.clone(), search_name, &search);
        }
    }

    if instances.len() > 0 {
        let c_source = crate::c_gen::gen_lib::generate_lib(&ctx, include_blocks, include_dependencies, instances).expect("failed to generate library");
        if let Some(out_path) = args.output {
            let mut file = std::fs::File::create(out_path).expect("failed to open output file");
            file.write_all(c_source.as_bytes()).expect("failed to write output file");
        } else {
            println!("{}", c_source);
        }
    } else {
        eprintln!("No instances");
    }

    if let Some(html_path) = args.html {
        let html_src = viz.into_html(&mut type_dict, vec![
            PathBuf::from_str("file:///home/micha/projects/syntaxAlchemist/ldmc/example-layout.csv").unwrap()
        ]);
        let mut output = std::fs::File::create(html_path).expect("couldnt open file");
        write!(output, "{}", html_src);
    }
}
