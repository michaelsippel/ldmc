async function clear_search_state() {
  if (currentRequestId) {
    abortRequest(currentRequestId);
    currentRequestId = null;
  }
  graphAnimPaused = true;

  await sleep(250);

  setSearchState(null);
  disable_codegen();
}

function clear_morph_decl() {
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value = "";
  clear_search_state();
}

function insert_radix_example() {
  let morphdecl = document.getElementById("morphdecl");
  clear_search_state();
  morphdecl.value =
    "morph_radix:\n\
    ℕ\n\
    ~ <PosInt 10 BigEndian>\n\
    ~ [~<LengthPrefix native.UInt64>\n\
         <Digit 10>~Char~Ascii~native.UInt8 ]\n\
--> ℕ\n\
    ~ <PosInt 16 BigEndian>\n\
    ~ [~<LengthPrefix native.UInt64>\n\
         <Digit 16>~Char~Ascii~native.UInt8 ]";
}

function insert_angle_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_angle:\n\
    Angle ~ Degrees ~ ℝ ~ native.Float64\n\
--> Angle ~ Radians ~ ℝ ~ native.Float64";
}

function insert_temp_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_temp:\n\
    Temperature ~ Fahrenheit ~ ℝ ~ native.Float64\n\
--> Temperature ~ Celsius ~ ℝ ~ native.Float64";
}

function insert_pt100_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_pt100_to_human:\n\
    Temperature ~ PT100 ~ Resistance\n\
  ~ <WheatstoneBridge 3 4700 100 1300>\n\
  ~ Potential ~ Volts\n\
  ~ ℝ ~ <QuantizedLinear 0 1 4096>\n\
  ~ ℕ ~ <ℤ_ 0> ~ native.UInt64\n\
\n\
--> Temperature ~ Celsius\n\
  ~ ℝ ~ <PosReal 10 BigEndian>\n\
  ~ [~<LengthPrefix native.UInt64>\n\
         <Digit 10>~Char~Ascii\n\
        ~<Restricted 0>~native.UInt8 ]";
}

function insert_color_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_RGBAu16_to_HSVAf32 :\n\
  RgbaColor ~ RGB ~ {\n\
    red: ℝ ~ <QuantizedLinear 0 1 65535>\n\
      ~ ℕ ~ <PosInt 256 BigEndian>\n\
      ~ [~<StaticLength 2> <Digit 256>~<ℤ_ 256>~native.UInt8 ];\n\
    green: ℝ ~ <QuantizedLinear 0 1 65535>\n\
      ~ ℕ ~ <PosInt 256 BigEndian>\n\
      ~ [~<StaticLength 2> <Digit 256>~<ℤ_ 256>~native.UInt8 ];\n\
    blue: ℝ ~ <QuantizedLinear 0 1 65535>\n\
      ~ ℕ ~ <PosInt 256 BigEndian>\n\
      ~ [~<StaticLength 2> <Digit 256>~<ℤ_ 256>~native.UInt8 ];\n\
    alpha: ℝ ~ <QuantizedLinear 0 1 65535>\n\
      ~ ℕ ~ <PosInt 256 BigEndian>\n\
      ~ [~<StaticLength 2> <Digit 256>~<ℤ_ 256>~native.UInt8 ];\n\
  }\n\
\n\
--> RgbaColor ~ HSV ~ { \n\
    hue: Angle ~ Turns ~ ℝ ~ native.Float32;\n\
    saturation: ℝ ~ native.Float32;\n\
    value: ℝ ~ native.Float32;\n\
    alpha: ℝ ~ native.Float32;\n\
  }";
}

function insert_energy_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_energy:\n\
    Energy ~ Joule ~ ℝ ~ native.Float32\n\
--> Energy ~ Wh\n\
    ~ ℝ\n\
    ~ <PosReal 10 BigEndian>\n\
    ~ [~<ValueTerminated 0>\n\
          <Digit 10>~Char~Ascii\n\
          ~native.UInt8 ]";
}

function insert_month_example() {
  clear_search_state();
  let morphdecl = document.getElementById("morphdecl");
  morphdecl.value =
    "morph_month:\n\
       JulianMonth ~ <ℤ_ 12>\n\
     ~ ℕ ~ <PosInt 10 BigEndian>\n\
     ~ [~<ValueTerminated 0> <Digit 10>~Char~Ascii~native.UInt8]\n\
  --> JulianMonth\n\
    ~ english.Monthname\n\
    ~ [~<ValueTerminated 0> Char~Ascii~native.UInt8]";
}
