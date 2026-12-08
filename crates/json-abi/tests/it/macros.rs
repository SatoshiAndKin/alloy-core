macro_rules! assert_ser_de {
    ($type:ty, $value:expr) => {{
        let ser = sonic_rs::to_string(&$value).unwrap();
        let de: $type = sonic_rs::from_str(&ser).unwrap();
        assert_eq!(&$value, &de, "Original value and deserialized value do not match.");
    }};
}

macro_rules! assert_json_eq {
    ($left:expr, $right:expr) => {{
        let left_val: sonic_rs::Value = sonic_rs::from_str($left).unwrap();
        let right_val: sonic_rs::Value = sonic_rs::from_str($right).unwrap();
        assert_eq!(left_val, right_val, "JSON values are not equal: {} != {}", $left, $right);
    }};
}
