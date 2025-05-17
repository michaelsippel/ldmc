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
    }, ariadne::{Color, Label, Report, ReportKind, Source}, clap::Parser, laddertypes::{
        morphism::MorphismType, BimapTypeDict, Morphism
    }, parser::morphism_type_parser, std::{io::Write, path::PathBuf, str::FromStr, sync::{Arc, RwLock}}, tiny_ansi::TinyAnsi, viz::ModulePos, walkdir::WalkDir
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

fn basename_without_extension(path: &PathBuf) -> Option<String> {
    path.file_stem()  // Gets the file name without extension
        .and_then(|stem| stem.to_str().map(|s| s.to_string()))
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

    let mut viz_nodes = Vec::new();
    let mut modules = std::collections::HashMap::new();

    let mut i = 0;
    let mut n_modules = mb_paths.len();

    for mb_path in mb_paths {
        let rot = 6.283 *  (i as f64) / (n_modules as f64);
        i += 1;

        let radius = 1000.0 + 500.0 * f64::sin(3.0*rot);
        let modpos = (2.0*radius*rot.cos(), radius*rot.sin());

        modules.insert(
           basename_without_extension(&mb_path).unwrap(),
           ModulePos {
               x:  modpos.0,
               y:  modpos.1,
               max_morphisms: 0,
               next_pos_count: 0
           });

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
                    viz_nodes.push( viz::VizNode {
                        module: basename_without_extension(&mb_path).unwrap(),
                        morph: m.clone()
                    });
                    if let Some(m) = modules.get_mut(&basename_without_extension(&mb_path).unwrap()) {
                        m.max_morphisms += 1;
                    }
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

    if let Some(html_path) = args.html {
        let mut viz = viz::Visualization { nodes: viz_nodes, modules };
        let html_src = viz.into_html(&mut type_dict, vec![
            PathBuf::from_str("file:///home/micha/projects/syntaxAlchemist/ldmc/example-layout.csv").unwrap()
        ]);
        let mut output = std::fs::File::create(html_path).expect("couldnt open file");
        write!(output, "{}", html_src);
    }

    // 2. Generate Morphisms
    let mut instances = Vec::new();
    let mut morph_graph = MorphismGraph::new(morphism_base);
    for morph_decl in args.morphisms.iter() {
        use chumsky::Parser;
        if let Ok((name, src_type, dst_type)) = morphism_type_parser(ctx.clone()).parse(morph_decl.as_str()) {
            let ty = MorphismType{ src_type, dst_type, Γ: vec![], bounds: vec![] };
            match morph_graph.search(ty) {
                (Ok(instance), search) => instances.push( (name, instance) ),
                (Err(err), search) => {
                    eprintln!("err");
                }
            }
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
}
