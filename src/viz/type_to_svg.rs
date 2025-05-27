use laddertypes::{TypeTerm, TypeID, TypeDict};

pub fn unparse_type_to_svg(
    dict: &mut impl TypeDict,
    t: &TypeTerm
) -> String {
    match t {
        TypeTerm::Char(c) => {
            format!(r##"
                <tspan class="value">&apos;{}&apos;</tspan>
            "##, c)
        }
        TypeTerm::Num(n) => {
            format!(r##"
                <tspan class="value">{}</tspan>
            "##, n)
        }
        TypeTerm::TypeID(TypeID::Fun(fun_id)) => {
            format!(r##"
                <tspan class="type">{}</tspan>
            "##, dict.get_typename(&TypeID::Fun(*fun_id)).unwrap())
        }
        TypeTerm::TypeID(TypeID::Var(var_id)) => {
            format!(r##"
                <tspan class="typevar">{}</tspan>
            "##, dict.get_typename(&TypeID::Var(*var_id)).unwrap())
        }
        TypeTerm::Spec(args) => {
            let mut s = String::new();

            s.push_str(&r##"<tspan class="bracket">⟨</tspan>"##);

            for a in args.iter() {
                s.push_str(&unparse_type_to_svg(dict, a));
                s.push_str(" ");
            }

            s.push_str(&r##"<tspan class="bracket">⟩</tspan>"##);

            s
        }
        TypeTerm::Func(args) => {
            let mut s = String::new();

            for (i,a) in args.iter().enumerate() {
                s.push_str(&unparse_type_to_svg(dict, a));

                if i+1 != args.len() {
                    s.push_str(&r##"<tspan class="arrow">⟶</tspan>"##);
                }
            }

            s
        }
        TypeTerm::Seq { seq_repr, items } => {
            let mut s = String::new();
            s.push_str(&r##"<tspan class="bracket">[</tspan>"##);

            if let Some(r) = seq_repr {
                s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                s.push_str(&unparse_type_to_svg(dict, r));
            }

            for a in items.iter() {
                s.push_str(&unparse_type_to_svg(dict, a));
            }

            s.push_str(&r##"<tspan class="bracket">]</tspan>"##);
            s
        }
        TypeTerm::Struct { struct_repr, members } => {
            let mut s = String::new();
            s.push_str(&r##"<tspan class="bracket">{</tspan>"##);

            if let Some(r) = struct_repr {
                s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                s.push_str(&unparse_type_to_svg(dict, r));
            }

            for m in members.iter() {
                s.push_str(&format!(r##"
                        <tspan class="typevar">{}</tspan>
                        <tspan class="infix">:</tspan>
                        {}
                        <tspan class="infix">;</tspan>
                    "##,
                    m.symbol,
                    unparse_type_to_svg(dict, &m.ty)
                ));
            }

            s.push_str(&r##"<tspan class="bracket">}</tspan>"##);
            s
        }
        TypeTerm::Ladder(rungs) => {
            let mut s = String::new();

            for (i,a) in rungs.iter().enumerate() {
                s.push_str(&unparse_type_to_svg(dict, a));

                if i+1 != rungs.len() {
                    s.push_str(&r##"<tspan class="infix">~</tspan>"##);
                }
            }

            s
        }
        _ => { "".into() }
    }
}
