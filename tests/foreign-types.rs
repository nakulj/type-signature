//! Test the implementations for types from optional dependencies.
//!
//! Part of the API for this crate is that the values don't change.

#[cfg(feature = "enum-map")]
mod enum_map_tests {
    use enum_map::{Enum, EnumMap};
    use type_signature::TypeSignature;

    /// Implement [`Enum`] for a fieldless enum with the given variants in order.
    macro_rules! impl_enum {
        ($ty:ident { $( $variant:ident ),+ }) => {
            impl Enum for $ty {
                type Array<V> = [V; [$( Self::$variant ),+].len()];

                fn from_usize(value: usize) -> Self {
                    [$( Self::$variant ),+]
                        .into_iter()
                        .nth(value)
                        .expect("value is less than the number of variants")
                }

                fn into_usize(self) -> usize {
                    self as usize
                }
            }
        };
    }

    #[derive(TypeSignature)]
    enum Side {
        Left,
        Right,
    }

    #[derive(TypeSignature)]
    enum End {
        Front,
        Back,
    }

    #[derive(TypeSignature)]
    #[type_signature(rename = "Side")]
    enum SideWithCenter {
        Left,
        Center,
        Right,
    }

    impl_enum!(Side { Left, Right });
    impl_enum!(End { Front, Back });
    impl_enum!(SideWithCenter {
        Left,
        Center,
        Right
    });

    #[test]
    fn test_enum_map_hash_is_stable() {
        assert_eq!(EnumMap::<Side, u32>::CONST_HASH, 0xb4aa_3f81_6371_0c6c);
    }

    #[test]
    fn test_enum_map_key_changes_hash() {
        assert_ne!(
            EnumMap::<Side, u32>::CONST_HASH,
            EnumMap::<End, u32>::CONST_HASH
        );
        assert_ne!(
            EnumMap::<Side, u32>::CONST_HASH,
            EnumMap::<SideWithCenter, u32>::CONST_HASH
        );
    }

    #[test]
    fn test_enum_map_value_changes_hash() {
        assert_ne!(
            EnumMap::<Side, u32>::CONST_HASH,
            EnumMap::<Side, i32>::CONST_HASH
        );
    }

    #[test]
    fn test_enum_map_differs_from_array() {
        assert_ne!(EnumMap::<Side, u32>::CONST_HASH, <[u32; 2]>::CONST_HASH);
    }
}

#[cfg(feature = "heapless")]
mod heapless_tests {
    use type_signature::TypeSignature;

    #[test]
    fn test_heapless_vec_hash_is_stable() {
        assert_eq!(heapless::Vec::<u8, 1024>::CONST_HASH, 0x6181_1558_33a6_265a);
    }

    #[test]
    fn test_heapless_vec_element_changes_hash() {
        assert_ne!(
            heapless::Vec::<u8, 4>::CONST_HASH,
            heapless::Vec::<i8, 4>::CONST_HASH
        );
    }

    #[test]
    fn test_heapless_vec_capacity_changes_hash() {
        assert_ne!(
            heapless::Vec::<u8, 4>::CONST_HASH,
            heapless::Vec::<u8, 8>::CONST_HASH
        );
    }

    #[test]
    fn test_heapless_vec_differs_from_slice_and_array() {
        assert_ne!(heapless::Vec::<u8, 4>::CONST_HASH, <[u8]>::CONST_HASH);
        assert_ne!(heapless::Vec::<u8, 4>::CONST_HASH, <[u8; 4]>::CONST_HASH);
    }
}
