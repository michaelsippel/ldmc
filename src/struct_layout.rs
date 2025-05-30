

use laddertypes::{parser::*, DesugaredTypeTerm, StructMember, TypeDict, TypeID, TypeTerm};

#[derive(Clone, Copy, Debug)]
pub enum ObjectSize {
    Static(u64),
    Dynamic(/* function to get size at runtime */),
    Unknown
}

impl std::ops::Add for ObjectSize {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        match (self, rhs) {
            (ObjectSize::Unknown, _) |
            (_, ObjectSize::Unknown)
                => ObjectSize::Unknown,

            (ObjectSize::Dynamic(), _) |
            (_, ObjectSize::Dynamic())
                => ObjectSize::Dynamic(),

            (ObjectSize::Static(s1), ObjectSize::Static(s2)) => ObjectSize::Static(s1 + s2),
        }
    }
}

impl std::ops::Mul for ObjectSize {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        match (self, rhs) {
            (ObjectSize::Unknown, _) |
            (_, ObjectSize::Unknown)
                => ObjectSize::Unknown,

            (ObjectSize::Dynamic(), _) |
            (_, ObjectSize::Dynamic())
                => ObjectSize::Dynamic(),

            (ObjectSize::Static(s1), ObjectSize::Static(s2)) => ObjectSize::Static(s1 * s2),
        }
    }
}

pub fn get_type_size( dict: &mut impl TypeDict, ty: TypeTerm ) -> ObjectSize {
    match &ty {
        TypeTerm::Id(tyid) => {
                 if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.UInt8") { ObjectSize::Static(1) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.UInt16") { ObjectSize::Static(2) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.UInt32") { ObjectSize::Static(4) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.UInt64") { ObjectSize::Static(8) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.Address") { ObjectSize::Static(8) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.Float32") { ObjectSize::Static(4) }
            else if TypeID::Fun(*tyid) == dict.get_typeid_creat("native.Float64") { ObjectSize::Static(8) }
            else {
                ObjectSize::Unknown
            }
        },

        TypeTerm::Ladder(rungs) => {
            get_type_size(dict, rungs.last().unwrap().clone() )
        }

        TypeTerm::Struct { struct_repr, members } => {
            let layout = StructLayout::parse_sugared(dict, ty).expect("invalid struct");
            layout.get_size()
        }

        TypeTerm::Seq { seq_repr, items } => {
            if let Some(seq_repr) = seq_repr {
                dict.add_typename("Length".into());
                dict.add_typename("LengthType".into());
                dict.add_typename("TerminatorValue".into());

                if let Ok(σ) = laddertypes::unify(
                    &seq_repr.clone(),
                    &dict.parse("<StaticLength Length>").expect("")
                ) {
                    if let Some(TypeTerm::Num(len)) = σ.get(&dict.get_varid("Length").expect("")) {
                        ObjectSize::Static(*len as u64) * get_type_size(dict, items.first().unwrap().clone())
                    } else {
                        ObjectSize::Unknown
                    }
                }
                else if let Ok(σ) = laddertypes::unify(
                    &seq_repr.clone(),
                    &dict.parse("<LengthPrefix LengthType>").expect("")
                ) {
                    ObjectSize::Dynamic()
                }
                else if let Ok(σ) = laddertypes::unify(
                    &seq_repr.clone(),
                    &dict.parse("<ValueTerminated TerminatorValue>").expect("")
                ) {
                    ObjectSize::Dynamic()
                }
                else {
                    ObjectSize::Unknown
                }
            } else {
                ObjectSize::Unknown
            }
        }

        _ => ObjectSize::Unknown
    }

}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutType {
    Aligned,
    Packed
}

impl LayoutType {
    pub fn parse( dict: &mut impl TypeDict, ty: &DesugaredTypeTerm ) -> Option< LayoutType > {
        if ty == &dict.parse_desugared("Aligned").expect("parse") {
            Some(LayoutType::Aligned)
        } else if ty == &dict.parse_desugared("Packed").expect("parse") {
            Some(LayoutType::Packed)
        } else {
            None
        }
    }

    pub fn unparse(&self, dict: &mut impl TypeDict) -> DesugaredTypeTerm {
        match self {
            LayoutType::Aligned => dict.parse_desugared("Aligned").unwrap(),
            LayoutType::Packed => dict.parse_desugared("Packed").unwrap()
        }
    }
}

#[derive(Clone)]
pub struct StructLayout {
    pub ty: laddertypes::DesugaredTypeTerm,
    pub layout: LayoutType,
    pub members: Vec< StructMember >,
    offsets: std::collections::HashMap< String, u64 >,
    size: ObjectSize
}

impl StructLayout {
    pub fn get_type(&self) -> DesugaredTypeTerm {
        self.ty.clone()
    }

    pub fn get_size(&self) -> ObjectSize {
        self.size
    }

    pub fn get_offset(&self, name: &String) -> u64 {
        *self.offsets.get(name).expect("")
    }

    pub fn init_offsets(&mut self, dict: &mut impl TypeDict) {
        let mut offset = 0;

        for StructMember{symbol: field_name, ty: field_type} in self.members.iter() {
            //let field_c_type = crate::c_gen::get_c_repr_type(dict, field_type.clone(), true).expect("cant get c-repr for struct field");
            match get_type_size( dict, field_type.clone() ) {
                ObjectSize::Static(field_size) => {
                    match self.layout {
                        LayoutType::Aligned => {
                            // add padding to get natural alignment of current member
                            if offset % field_size > 0 {
                                offset = field_size * ((offset / field_size)+1);
                            }
                        }
                        LayoutType::Packed => {
                            // no padding
                        }
                    }

                    // take offset
                    self.offsets.insert(field_name.clone(), offset);

                    // advance by current size
                    offset += field_size;
                }
                ObjectSize::Dynamic() => {
                    eprintln!("dynamically sized Field in struct!");
                    self.offsets.insert(field_name.clone(), offset);
                    self.size = ObjectSize::Dynamic();
                    return;
                }
                ObjectSize::Unknown => {
                    eprintln!("Struct member `{}` has unknown size!", field_name);
                    self.offsets.insert(field_name.clone(), offset);
                    self.size = ObjectSize::Unknown;
                    return;
                }
            }
        }

        match self.size {
            ObjectSize::Dynamic() => {

            }
            _ => {
                self.size = ObjectSize::Static(offset);
            }
        }
    }

    pub fn parse(dict: &mut impl TypeDict, struct_type: &DesugaredTypeTerm) -> Option <Self> {
        let st = struct_type.clone().strip().sugar(dict).normalize();
        Self::parse_sugared(dict, st)
    }

    pub fn parse_sugared(dict: &mut impl TypeDict, st: TypeTerm) -> Option <Self> {
        eprintln!("{}", st.pretty(dict, 0));
        match st.clone() {
            TypeTerm::Struct{ struct_repr, members } => {
                let mut sl = StructLayout {
                    ty: st.desugar(dict),
                    layout: if let Some(sr) = struct_repr {
                        let sr = sr.desugar(dict);
                        LayoutType::parse( dict, &sr ).expect("invalid struct layout type")
                    } else {
                        eprintln!("choose default struct repr");
                        LayoutType::Aligned
                    },

                    members,
                    offsets: std::collections::HashMap::new(),
                    size: ObjectSize::Unknown
                };
                sl.init_offsets(dict);

                Some(sl)
            }

            _ => {
                eprintln!("not a struct");
                None
            }
        }
    }
}
