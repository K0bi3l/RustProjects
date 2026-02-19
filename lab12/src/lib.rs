use std::collections::HashMap;
use std::hash::Hash;

#[macro_export]
macro_rules! string {
    ($s:expr) => {
        String::from($s)
    };
}

pub trait StateMachine<S> {
    fn step(&self, state: S) -> Option<S>;
}

#[macro_export]
macro_rules! impl_state_machine {
    ($name:ident, [ $($start:tt -> $end:tt);* $(;)? ]) => {
        pub struct $name {
            pub transitions: std::collections::HashMap<i32, i32>,
        }

        impl $name {
            pub fn new() -> Self {
                const END: i32 = -1;
                let mut transitions = std::collections::HashMap::new();
                $(
                    let start_val = $start;
                    let target = $crate::impl_state_machine!(@parse_target $end, END);
                    transitions.insert(start_val, target);
                )*
                Self { transitions }
            }
        }

        impl $crate::StateMachine<i32> for $name {
            fn step(&self, state: i32) -> Option<i32> {
                self.transitions.get(&state).copied().and_then(|next| {
                    if next == -1 { None } else { Some(next) }
                })
            }
        }
    };

    (@parse_target END, $end_val:expr) => { $end_val };
    (@parse_target $target:expr, $end_val:expr) => { $target };
}

impl<S> StateMachine<S> for HashMap<S, S>
where
    S: Clone + Eq + Hash,
{
    fn step(&self, state: S) -> Option<S> {
        self.get(&state).cloned()
    }
}

pub fn join_machines<'a, S, M1, M2>(x: M1, y: M2) -> Vec<Box<dyn StateMachine<S> + 'a>>
where
    S: 'a,
    M1: StateMachine<S> + 'a,
    M2: StateMachine<S> + 'a,
{
    vec![Box::new(x), Box::new(y)]
}

#[cfg(test)]
mod tests {
    use super::*;

    impl_state_machine!(MyMachine, [
        1 -> 3;
        2 -> 3;
        3 -> 4;
        4 -> END;
    ]);

    #[test]
    fn test_flow() {
        let m1 = MyMachine::new();
        let mut m2 = HashMap::new();
        m2.insert(10, 20);

        let machines = join_machines(m1, m2);

        assert_eq!(machines[0].step(1), Some(3));
        assert_eq!(machines[0].step(4), None);

        assert_eq!(machines[1].step(10), Some(20));
    }
}