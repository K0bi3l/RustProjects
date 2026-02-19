#[derive(Debug,Clone,Default)]
struct NumberWithUnit {
    unit: String,
    value: f64
}

impl NumberWithUnit {
    fn unitless(value: f64) -> NumberWithUnit {
        NumberWithUnit
        {
            value,
            unit: String::new()
        }
    }
    fn with_unit(value: f64, unit: String) -> NumberWithUnit {
        NumberWithUnit {
            value,
            unit
        }
    }
    fn with_unit_from(other: NumberWithUnit, value: f64) -> NumberWithUnit {
        NumberWithUnit {
            value,
            unit: other.unit.clone()
        }
    }
    fn add(self, other: NumberWithUnit) -> NumberWithUnit {
        if self.unit == other.unit {
            NumberWithUnit::with_unit(self.value + other.value, self.unit)
        }
        else {
            self
        }
    }

    fn add_in_place(& mut self, other: &NumberWithUnit) {
        if self.unit == other.unit {
            self.value += other.value;
        }
    }

    fn mul(self, other: NumberWithUnit) -> NumberWithUnit {
        NumberWithUnit {
            value: self.value * other.value,
            unit: format!("{} * {}", self.unit, other.unit)
        }
    }

    fn mul_in_place(& mut self, other: &NumberWithUnit) {
        self.value *=  other.value;
        self.unit = format!("{} * {}", self.value, self.unit);
    }

    fn div(self, other: NumberWithUnit) -> NumberWithUnit {
        NumberWithUnit {
            value: self.value / other.value,
            unit: format!("{} / {}", self.value, self.unit)
        }
    }

    fn div_in_place(& mut self, other: &NumberWithUnit) {
        self.value /= other.value;
        self.unit = format!("{} / {}", self.unit, other.unit);
    }

    fn mul_vals(nums: &[NumberWithUnit]) -> NumberWithUnit {
        let mut value: f64 = 1.0;
        let mut unit: String = String::new();
        let mut flag = false;
        for num in nums {
            value *= num.value;
            if flag {
                unit.push('*');
            }
            else {
                flag = true;
            }
            unit.push_str(num.unit.as_str());
        }
        NumberWithUnit {
            value,
            unit
        }
    }
    fn mul_vals_vec(nums: Vec<NumberWithUnit>) -> NumberWithUnit {
        let mut value: f64 = 1.0;
        let mut unit: String = String::new();
        let mut flag = false;
        for num in nums {
            value *= num.value;
            if flag {
                unit.push('*');
            }
            else {
                flag = true;
            }

            unit.push_str(num.unit.as_str());
        }
        NumberWithUnit {
            value,
            unit
        }
    }
}

struct DoubleString(String, String);

impl DoubleString {
    fn from_strs(str_1: &str, str_2: &str) -> DoubleString {
        DoubleString(str_1.to_string(), str_2.to_string())
    }
    fn from_strings(str_1: &String, str_2: &String) -> DoubleString {
        DoubleString(str_1.to_string(), str_2.to_string())
    }
    fn show(&self) {
        println!("({}, {})", self.0, self.1);
    }
}

fn main() {
    let unitless = NumberWithUnit::unitless(10.0);
    println!("unitless: {:#?}",unitless);
    let with_unit = NumberWithUnit::with_unit(10.0, String::from("pounds"));
    println!("with unit: {:#?}",with_unit);
    let with_unit_from = NumberWithUnit::with_unit_from(with_unit, 12.0);
    println!("with unit from {:#?}",with_unit_from);

    let velocity = NumberWithUnit::with_unit(10.0, String::from("km/h"));
    let road = NumberWithUnit::with_unit( 12.0, String::from("km"));

    let time = road.div(velocity);
    println!("time: {:#?}",time);

    let s1 = NumberWithUnit::with_unit(10.0, String::from("km"));
    let s2 = NumberWithUnit::with_unit(15.0, String::from("km"));
    let s3 = s1.add(s2);
    let mut s4 = NumberWithUnit::with_unit(20.0, String::from("km"));
    s4.add_in_place(&s3);

    let s1 = NumberWithUnit::with_unit(10.0, String::from("km"));
    let s2 = NumberWithUnit::with_unit(15.0, String::from("km"));
    let s3 = s1.mul(s2);
    println!("s1 mul s2: {:#?}",s3);

    let mut s = NumberWithUnit::with_unit(10.0, String::from("km"));
    let t = NumberWithUnit::with_unit(10.0, String::from("h"));
    s.div_in_place(&t);
    println!("v: {:#?}",s);

    let mut power = NumberWithUnit::with_unit(5.0, String::from("W"));
    power.mul_in_place(&time);
    let energy = power;
    println!("energy: {:#?}",energy);

    let nums = [NumberWithUnit::with_unit(10.0, String::from("W")),
        NumberWithUnit::with_unit(12.0, String::from("km")),
        NumberWithUnit::with_unit(10.0, String::from("J")),
        NumberWithUnit::with_unit(12.0, String::from("s"))];
    let nums_vec = vec![NumberWithUnit::with_unit(10.0, String::from("W")),
        NumberWithUnit::with_unit(12.0, String::from("km")),
        NumberWithUnit::with_unit(10.0, String::from("J")),
        NumberWithUnit::with_unit(10.0, String::from("s"))];
    let mul_a = NumberWithUnit::mul_vals(&nums);
    let mul_b = NumberWithUnit::mul_vals(&nums);
    println!("mul_a: {:#?}",mul_a);
    println!("mul_b: {:#?}",mul_b);

    let nums_vec_cloned = nums_vec.clone();
    let mul_vec_a = NumberWithUnit::mul_vals_vec(nums_vec_cloned);
    let mul_vec_b = NumberWithUnit::mul_vals_vec(nums_vec);
    println!("mul_vec_a: {:#?}",mul_vec_a);
    println!("mul_vec_b: {:#?}",mul_vec_b);

    let string: String = String::from("string");
    let str_slice: &str = "string_slice";

    let double_1 = DoubleString::from_strs(&string,str_slice);
    double_1.show();
    //let double_2 = DoubleString::from_strings(&string, &str_slice);
    //double_2.show()
    let double_2 = DoubleString::from_strings(&string, &String::from("string2"));
    double_2.show()
}
