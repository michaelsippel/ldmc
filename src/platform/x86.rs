use std::collections::HashMap;

pub fn example_substitution() {
    let mut γ = HashMap::new();
    γ.insert(
        type_dict.get_typeid_creat(&"Byte"),
        type_dict.parse("<Seq~<StaticLength 8> Bit>").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt8"),
        type_dict.parse("ℤ_2^8 ~ <PosInt 2 LittleEndian> ~ <Seq~<StaticLength 8> <Digit 2> ~ Bit>").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt16"),
        type_dict.parse("ℤ_2^16 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 2> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ)
            .clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt32"),
        type_dict.parse("ℤ_2^32 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 4> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.UInt64"),
        type_dict.parse("ℤ_2^64 ~ <PosInt 256 LittleEndian> ~ <Seq~<StaticLength 8> <Digit 256> ~ x86.UInt8 >").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.Float32"),
        type_dict.parse("ℝ ~ IEEE-754.Float32 ~ <Seq~<StaticLength 4> Byte>").expect("parse")
            .apply_subst(&γ).clone()
    );
    γ.insert(
        type_dict.get_typeid_creat(&"x86.Float64"),
        type_dict.parse("ℝ ~ IEEE-754.Float64 ~ <Seq~<StaticLength 4> Byte>").expect("parse")
            .apply_subst(&γ).clone()
    );
}
