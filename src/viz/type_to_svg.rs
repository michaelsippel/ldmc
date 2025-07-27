use std::ops::Deref;
use laddertypes::{parser::*, Context, ContextPtr, TypeDict, TypeTerm};

#[derive(Clone, Debug)]
struct Atom {
    svg: String,
    width: f64,
    height: f64,
}

#[derive(Copy, Clone, Debug)]
enum Layout {
    Horizontal,
    Vertical
}

#[derive(Clone, Debug)]
enum DynTree {
    Collection{
        layout: Layout,
        opening: Option<Box<DynTree>>,
        closing: Option<Box<DynTree>>,
        children: Vec<DynTree>
    },
    Atom(Atom)
}

impl DynTree {
    pub fn get_width(&self) -> f64 {
        match self {
            DynTree::Atom(a) => a.width as f64,
            DynTree::Collection{ layout, opening, closing, children  } => {
                match layout {
                    Layout::Horizontal => {
                        let mut width = 0.0;
                        if let Some(opening) =opening.as_ref() {
                            width += opening.get_width();
                        }
                        if let Some(closing) = closing.as_ref() {
                            width += closing.get_width();
                        }
                        for c in children.iter() {
                            width += c.get_width();
                        }
                        width as f64
                    },
                    Layout::Vertical => {
                        let mut width = 0.0;
                        let indent = if let Some(opening) = opening.as_ref() {
                            opening.get_width()
                        } else { 0.0 };

                        for c in children.iter() {
                            width = f64::max( width, indent + c.get_width() );
                        }
                        if let Some(closing) = closing.as_ref() {
                            width = f64::max( width, closing.get_width());
                        }
                        width as f64
                    },
                }
            }
        }
    }

    pub fn bake_svg(&self, x: f64) -> (f64, f64, String) {
        let mut y = 0.0;
        let mut output = String::new();

        output.push_str(r##"<g class="dyntree">"##);

        let lines = self.bake_lines();
        let mut width = 0.0;
        for (line_width, line_height, line) in lines {
            width = f64::max( width, line_width );

            let yy = y + (line_height * 0.01);
            output.push_str(&format!(r##"
                <g transform="translate({x},{yy})">{line}</g>
            "##));
            y += line_height * 1.02;
        }

        output.push_str("</g>");
        (width, y, output)
    }

    pub fn bake_lines(&self) -> Vec< (f64, f64, String) > {
        let char_width = 7.3;
        let char_height = 12.0;
        let mut output_lines = Vec::new();
        let mut cur_line = String::new();
        let mut x = 0.0;
        let mut line_height = 0.0;

        match self {
            DynTree::Atom(a) => {
                cur_line.push_str(&format!(r##"<text style="font-family:monospace;">"##));
                cur_line.push_str(&a.svg);
                cur_line.push_str("</text>");
                x += char_width * a.width as f64;
                line_height = char_height;
            },
            DynTree::Collection{ layout, opening, closing, children  } => {
                match layout {
                    Layout::Horizontal => {
                        if let Some(opening) = opening.as_ref() {
                            let (opening_width, opening_height, opening_line) = opening.bake_svg(x);
                            cur_line.push_str(&opening_line);
                            x += opening_width;
                            line_height = f64::max(line_height, opening_height);
                        }

                        for c in children.iter() {
                            let (child_width, child_height, child_line) = c.bake_svg(x);
                            cur_line.push_str(&child_line);
                            x += child_width;
                            line_height = f64::max(line_height, child_height);
                        }

                        if let Some(closing) = closing.as_ref() {
                            let (closing_width, closing_height, closing_line) = closing.bake_svg(x);
                            cur_line.push_str(&closing_line);
                            x += closing_width;
                            line_height = f64::max(line_height, closing_height);
                        }
                    },
                    Layout::Vertical => {
                        let mut indent = 0.0;
                        if let Some(opening) = opening.as_ref() {
                            let (opening_width, opening_height, opening_line) = opening.bake_svg(x);
                            cur_line.push_str(&opening_line);
                            x += opening_width;
                            line_height = opening_height;
                            output_lines.push((x, line_height, cur_line));
                            cur_line = String::new();
                            line_height = 0.0;

                            indent = 2.0*7.3;
                        }

                        for c in children.iter() {
                            x = indent;
                            let (child_width, child_height, child_line) = c.bake_svg(x);
                            cur_line.push_str(&child_line);
                            line_height += child_height;
                            x += child_width;
                            output_lines.push((x, line_height, cur_line));
                            cur_line = String::new();
                            line_height = 0.0;
                        }
                        x = 0.0;
                        if let Some(closing) = closing.as_ref() {
                            let (closing_width, closing_height, closing_line) = closing.bake_svg(x);
                            cur_line.push_str(&closing_line);
                            line_height += closing_height;
                        }
                    },
                }
            }
        }

        output_lines.push((x, line_height, cur_line));
        output_lines
    }
}


impl DynTree {
    fn new_term_symbol(
        symb: &str,
        color: &str
    ) -> DynTree {
        DynTree::Atom(Atom {
            svg: format!(r##"<tspan stroke="{color}" fill="{color}">{symb}</tspan>"##),
            width: 1.3,
            height: 1.0,
        })
    }

    fn horizontal(children: Vec<DynTree>) -> DynTree {
        DynTree::Collection { layout: Layout::Horizontal, opening: None, closing: None, children }
    }

    fn vertical(children: Vec<DynTree>) -> DynTree {
        DynTree::Collection { layout: Layout::Vertical, opening: None, closing: None, children }
    }
}


fn laddertype_to_dynlayout(ctx: &ContextPtr, t: &TypeTerm) -> DynTree {
    let bracket_brown = "#68452E";
    let ladder_brown = "#AA6C19";
    let type_blue = "#2C83F0";
    let bind_green = "#208B49";
    let var_turquoise = "#40A790";
    let num_green = "#00AA0E";
    let delim_grey = "#856E4A";


    match t {
        TypeTerm::Id(id) => {
            let symbol = ctx.get_typename(*id).expect("cant get typename");
            DynTree::Atom(Atom{
                svg: format!(r##"<tspan fill="{type_blue}">{symbol}</tspan>"##),
                width: symbol.chars().count() as f64,
                height: 1.0
            })
        },
        TypeTerm::Var(id) => {
            let symbol = ctx.get_varname(*id).expect("cant get typename");
            DynTree::Atom(Atom{
                svg: format!(r##"<tspan fill="{var_turquoise}"> {symbol}</tspan>"##),
                width: symbol.chars().count() as f64,
                height: 1.0
            })
        },
        TypeTerm::Num(n) => {
            let symbol = format!("{}", n);
            DynTree::Atom(Atom{
                svg: format!(r##"<tspan fill="{num_green}"> {symbol}</tspan>"##),
                width: symbol.chars().count() as f64,
                height: 1.0
            })
        },
        TypeTerm::Char(_) => todo!(),
        TypeTerm::Univ { Γ, bounds, τ } => todo!(),
        TypeTerm::Spec(type_terms) => {
            DynTree::Collection {
                layout: Layout::Horizontal,
                opening: Some(Box::new(DynTree::new_term_symbol("〈", bracket_brown))),
                closing: Some(Box::new(DynTree::new_term_symbol("〉", bracket_brown))),
                children:  type_terms.iter().enumerate().map(|(i,m)| {
                    DynTree::Collection {
                        layout: Layout::Horizontal,
                        opening: None,
                        closing: None,
                        children: vec![
                            DynTree::Atom(Atom{ svg: "".into(), width: if i == 0 { 0.5 } else {1.5}, height: 1.0 }),
                            laddertype_to_dynlayout(ctx, m)
                        ]
                    }
                }).collect()
            }
        },
        TypeTerm::Func(type_terms) => todo!(),
        TypeTerm::Morph(type_term, type_term1) => todo!(),
        TypeTerm::Ladder(type_terms) => {
            let mut children = Vec::new();
            let mut ts = type_terms.iter();

            if let Some(t) = ts.next() {
                children.push(laddertype_to_dynlayout(ctx, t));
            }
            while let Some(t) = ts.next() {
                children.push(
                    DynTree::Collection {
                        layout: Layout::Horizontal,
                        opening: None,
                        closing: None,
                        children: vec![
                            DynTree::new_term_symbol("~", ladder_brown),
                            laddertype_to_dynlayout(ctx, t)
                        ]
                    }
                );
            }

            DynTree::Collection {
                layout: Layout::Vertical,
                opening: None,
                closing: None,
                children
            }
        },
        TypeTerm::Struct { struct_repr, members } => {
            DynTree::Collection {
                layout: Layout::Vertical,
                opening: Some(Box::new(DynTree::new_term_symbol("{", bracket_brown))),
                closing: Some(Box::new(DynTree::new_term_symbol("}", bracket_brown))),
                children: members.iter().map(|m| {
                    let symb = &m.symbol;
                    DynTree::horizontal(vec![
                        DynTree::Atom(Atom{ svg:
                            format!(r##"<tspan fill="{bind_green}">{symb}</tspan>"##), width: m.symbol.chars().count() as f64, height: 1.0 }),
                        DynTree::new_term_symbol(":", delim_grey),
                        DynTree::new_term_symbol(" ", "#fff"),
                        laddertype_to_dynlayout(ctx, &m.ty),
                        DynTree::new_term_symbol(";", delim_grey)
                    ])
                }).collect()
            }
        },
        TypeTerm::Enum { enum_repr, variants } => {
            DynTree::Collection {
                layout: Layout::Vertical,
                opening: Some(Box::new(DynTree::new_term_symbol("{", bracket_brown))),
                closing: Some(Box::new(DynTree::new_term_symbol("}", bracket_brown))),
                children: variants.iter().map(|m| {
                    DynTree::horizontal(vec![
                        DynTree::new_term_symbol("|", delim_grey),
                        DynTree::Atom(Atom{ svg: m.symbol.clone(), width: m.symbol.chars().count() as f64, height: 1.0 }),
                        DynTree::new_term_symbol(":", delim_grey),
                        DynTree::new_term_symbol(" ", "#fff"),
                        laddertype_to_dynlayout(ctx, &m.ty),
                    ])
                }).collect()
            }
        },
        TypeTerm::Seq { seq_repr, item } => {
            if let Some(seq_repr) = seq_repr {
                DynTree::vertical(vec![
                    DynTree::horizontal(vec![
                        DynTree::new_term_symbol("[", bracket_brown),
                        DynTree::new_term_symbol("~", ladder_brown),
                        laddertype_to_dynlayout(ctx, seq_repr),
                    ]),

                    DynTree::horizontal(vec![
                        DynTree::new_term_symbol("", "#fff"),
                        laddertype_to_dynlayout(ctx, item),
                        DynTree::new_term_symbol("]", bracket_brown),
                    ]),
                ])
            } else {
                DynTree::Collection {
                    layout: Layout::Horizontal,
                    opening: Some(Box::new(DynTree::new_term_symbol("[", bracket_brown))),
                    closing: Some(Box::new(DynTree::new_term_symbol("]", bracket_brown))),
                    children: vec![  laddertype_to_dynlayout(ctx, item) ]
                }
            }
        },
    }
}

pub fn unparse_type_to_svg(
    ctx: &ContextPtr,
    t: &TypeTerm
) -> (crate::request::VizNodeDim, String) {
    let l0 = laddertype_to_dynlayout(ctx, t);
    let (width, height, svg) = l0.bake_svg(0.0);
    let xoff = - 0.5*width;
    let yoff = - height;

    let bgwidth = width + 35.0;
    let bgheight = height + 35.0*0.5;
    (
        crate::request::VizNodeDim { width: bgwidth, height: bgheight },
    format!(r##"
        <g transform="translate({xoff},{yoff})">
        <rect x="-17" y="-17" width="{bgwidth}" height="{bgheight}" fill="#ddd3" />
        {svg}
        </g>
"##))
}
