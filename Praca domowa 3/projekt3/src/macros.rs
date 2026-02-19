#[macro_export]
macro_rules! dict {
    () => {
        $crate::Dict::new()
    };

    ($($key:expr => $value:expr),+ $(,)?) => {{
        let mut dict = $crate::Dict::new();
        $(
            dict.insert_str($key, $value);
        )+
        dict
    }};
}