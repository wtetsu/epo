use super::date::{self, MAX_EPOCH, MIN_EPOCH};
use boa_engine::object::JsObject;
use boa_engine::property::{Attribute, PropertyKey};
use boa_engine::{Context, JsValue};

const DEFINE_FUNCTIONS: &str = "
const range = (start, end) => {
  let s, e;
  if (end === undefined) {
    s = 0;
    e = start;
  } else {
    s = start;
    e = end;
  }
  const r = [];
  const inc = s < e ? 1 : -1;
  while (s !== e) {
    r.push(s);
    s += inc;
  }
  return r;
};
";

pub fn eval(js_code: &str) -> Result<Vec<i64>, String> {
    let mut context = Context::default();

    context.register_global_property("now", date::current_epoch(), Attribute::all());
    let r = context.eval(format!("{}{}", DEFINE_FUNCTIONS, js_code).as_str());

    match r {
        Ok(js_value) => match &js_value {
            JsValue::Integer(i) => {
                return Ok(vec![*i as i64]);
            }
            JsValue::Rational(f) => {
                return Ok(vec![rational_to_epoch(*f)?]);
            }
            JsValue::Object(o) => {
                let values = to_epoch_values(o, &mut context)?;
                return Ok(values);
            }
            _ => {}
        },
        Err(err) => {
            eprintln!("Uncaught {}", err.display());
        }
    }

    Err(format!("Invalid JavaScript code: {}", js_code))
}

fn to_epoch_values(obj: &JsObject, context: &mut Context) -> Result<Vec<i64>, String> {
    let mut values: Vec<i64> = Vec::new();

    let length_value = obj_get(obj, "length", context)?;

    if let JsValue::Integer(length) = length_value {
        for i in 0..length {
            let val = obj_get(obj, i, context)?;
            if let JsValue::Integer(i) = val {
                values.push(i as i64);
            } else if let JsValue::Rational(f) = val {
                values.push(rational_to_epoch(f)?);
            } else {
                return Err("value is not integer".to_string());
            }
        }
    } else {
        return Err("length is not integer".to_string());
    }
    Ok(values)
}

fn rational_to_epoch(f: f64) -> Result<i64, String> {
    if f.is_nan() {
        return Err("epoch value is NaN".to_string());
    }
    let i = f as i64;
    if (MIN_EPOCH..=MAX_EPOCH).contains(&i) {
        return Ok(i);
    }
    let kind = if i > MAX_EPOCH { "large" } else { "small" };
    let hint = if (MIN_EPOCH..=MAX_EPOCH).contains(&(i / 1000)) {
        format!(" (if it is in milliseconds, try {}/1000)", f)
    } else {
        "".to_string()
    };
    Err(format!("epoch value is too {}: {}{}", kind, f, hint))
}

fn obj_get<K>(obj: &JsObject, key: K, context: &mut Context) -> Result<JsValue, String>
where
    K: Into<PropertyKey>,
{
    let r = obj.get(key, context);
    match r {
        Ok(v) => Ok(v),
        Err(_) => Err("No such property".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_simple_number() {
        assert_eq!(vec!(0), eval("0").unwrap());
        assert_eq!(vec!(1651256673), eval("1651256673").unwrap());
        assert_eq!(vec!(253402207200), eval("253402207200").unwrap());
    }
    #[test]
    fn test_numbers() {
        assert_eq!(vec!(0, 1, 2), eval("[0,1,2]").unwrap());
        assert_eq!(vec!(-377705023200, -377705023201), eval("[-377705023200,-377705023201]").unwrap());
        assert_eq!(vec!(253402207199, 253402207200), eval("[253402207199,253402207200]").unwrap());

        assert_eq!(vec!(0, 1, 2), eval("[0.9,1.1,2.9]").unwrap());
    }

    #[test]
    fn test_scripts() {
        assert_eq!(vec!(997002999), eval("999*999*999").unwrap());

        assert_eq!(
            vec!(1651256673, 1651256674, 1651256675),
            eval("[0,1,2].map(a=>1651256673+a)").unwrap()
        );

        assert_eq!(
            vec!(1651256673, 1651256674, 1651256675, 1651256676, 1651256677),
            eval("[...Array(5).keys()].map(a=>1651256673+a)").unwrap()
        );
    }

    #[test]
    fn test_range() {
        assert_eq!(
            vec!(1651256673, 1651256674, 1651256675),
            eval("range(0, 3).map(a=>1651256673+a)").unwrap()
        );
        assert_eq!(
            vec!(1651256673, 1651256674, 1651256675),
            eval("range(3).map(a=>1651256673+a)").unwrap()
        );
        assert_eq!(
            vec!(1651256673, 1651256672, 1651256671),
            eval("range(0, -3).map(a=>1651256673+a)").unwrap()
        );
        assert_eq!(
            vec!(1651256673, 1651256672, 1651256671),
            eval("range(-3).map(a=>1651256673+a)").unwrap()
        );

        assert_eq!(0_usize, eval("range(100, 100).map(a=>1651256673+a)").unwrap().len());
        assert_eq!(0_usize, eval("range(-100, -100).map(a=>1651256673+a)").unwrap().len());
    }

    #[test]
    fn test_errors() {
        assert!(eval("253402207201").is_err());
        assert!(eval("-377705023202").is_err());
        assert!(eval("[0,253402207201]").is_err());

        // A millisecond value gets a hint
        let err = eval("1647165000000").unwrap_err();
        assert!(err.contains("try 1647165000000/1000"), "{}", err);
        assert!(!eval("1e20").unwrap_err().contains("milliseconds"));

        assert!(eval("NaN").is_err());
        assert!(eval("0/0").is_err());
        assert!(eval("[0,NaN]").is_err());
    }
}
