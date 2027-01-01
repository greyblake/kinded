#![allow(unused_imports)]
#![allow(dead_code)]
#![no_std]

extern crate alloc;

use kinded::Kinded;
use serde::{Deserialize, Serialize};

#[derive(Kinded, Serialize, Deserialize)]
#[kinded(derive(Serialize), attrs(serde(rename_all = "camelCase")))]
enum Role {
    Guest,
    User(i32),
    #[allow(dead_code)]
    Admin {
        id: i32,
    },
}

mod main_enum {
    use super::*;

    mod fn_kind {
        use super::*;

        #[test]
        fn should_convert_unit_variant() {
            let guest = Role::Guest;
            assert_eq!(guest.kind(), RoleKind::Guest);
        }

        #[test]
        fn should_convert_unnamed_variant() {
            let user = Role::User(13);
            assert_eq!(user.kind(), RoleKind::User);
        }

        #[test]
        fn should_convert_named_variant() {
            let admin = Role::Admin { id: 404 };
            assert_eq!(admin.kind(), RoleKind::Admin);
        }
    }

    mod traits {
        use super::*;
        use kinded::Kinded;

        fn compute_kind<T: Kinded>(val: T) -> <T as Kinded>::Kind {
            val.kind()
        }

        #[test]
        fn should_implement_kinded() {
            let admin = Role::Admin { id: 32 };
            assert_eq!(compute_kind(admin), RoleKind::Admin);
        }
    }
}

mod kind_enum {
    use super::RoleKind;

    mod traits {
        extern crate alloc;
        use alloc::format;

        use super::super::{Role, RoleKind};

        #[test]
        fn should_implement_debug() {
            assert_eq!(format!("{:?}", RoleKind::Guest), "Guest")
        }

        #[test]
        fn should_implement_clone() {
            let _ = RoleKind::Admin;
        }

        #[test]
        fn should_implement_copy() {
            fn receive_copy<T: Copy>() {}

            receive_copy::<RoleKind>();
        }

        #[test]
        fn should_implement_eq() {
            assert!(RoleKind::Guest.eq(&RoleKind::Guest));
            assert!(!RoleKind::Guest.eq(&RoleKind::User));
        }

        #[test]
        fn should_implement_from() {
            let user = Role::User(123);
            assert_eq!(RoleKind::from(user), RoleKind::User);
        }

        #[test]
        fn should_implement_from_ref() {
            let guest = Role::Guest;
            assert_eq!(RoleKind::from(&guest), RoleKind::Guest);
        }

        mod display_trait {
            extern crate alloc;
            use alloc::{format, string::ToString};

            use super::RoleKind;

            #[test]
            fn should_implement_display() {
                let guest = RoleKind::Guest;
                assert_eq!(format!("{guest}"), "Guest");

                let user = RoleKind::User;
                assert_eq!(format!("{user}"), "User");
            }

            #[test]
            fn should_display_snake_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "snake_case")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "hot_mate")
            }

            #[test]
            fn should_display_camel_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "camelCase")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "hotMate")
            }

            #[test]
            fn should_display_pascal_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "PascalCase")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "HotMate")
            }

            #[test]
            fn should_display_screaming_snake_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "SCREAMING_SNAKE_CASE")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "HOT_MATE")
            }

            #[test]
            fn should_display_kebab_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "kebab-case")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "hot-mate")
            }

            #[test]
            fn should_display_screaming_kebab_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "SCREAMING-KEBAB-CASE")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "HOT-MATE")
            }

            #[test]
            fn should_display_title_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "Title Case")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "Hot Mate")
            }

            #[test]
            fn should_display_lower_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "lowercase")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "hotmate")
            }

            #[test]
            fn should_display_upper_case() {
                #[derive(kinded::Kinded)]
                #[kinded(display = "UPPERCASE")]
                enum Drink {
                    HotMate,
                }

                assert_eq!(DrinkKind::HotMate.to_string(), "HOTMATE")
            }
        }

        mod from_str_trait {
            extern crate alloc;
            use alloc::string::ToString;

            #[derive(kinded::Kinded)]
            enum Mate {
                HotMate,
                Terere,
            }

            #[test]
            fn should_implement_from_str_trait() {
                let kind: MateKind = "Terere".parse().unwrap();
                assert_eq!(kind, MateKind::Terere);

                let kind: MateKind = "HotMate".parse().unwrap();
                assert_eq!(kind, MateKind::HotMate);
            }

            #[test]
            fn should_parse_alternative_cases() {
                // All possible alternatives of HoteMate
                let hot_mate_alternatives = [
                    "hot_mate", // snake_case
                    "hotMate",  // camelCase
                    "HotMate",  // PascalCase
                    "HOT_MATE", // SCREAMING_SNAKE_CASE
                    "hot-mate", // kebab-case
                    "HOT-MATE", // SCREAMING-KEBAB-CASE
                    "Hot Mate", // Title Case
                    "hotmate",  // lowercase
                    "HOTMATE",  // UPPERCASE
                ];
                for alt in hot_mate_alternatives {
                    let kind: MateKind = alt.parse().unwrap();
                    assert_eq!(kind, MateKind::HotMate);
                }

                // Just a few alternatives of Terere
                let terere_alternatives = ["terere", "TERERE", "Terere"];
                for alt in terere_alternatives {
                    let kind: MateKind = alt.parse().unwrap();
                    assert_eq!(kind, MateKind::Terere);
                }
            }

            #[test]
            fn should_return_error_on_failure() {
                let error: kinded::ParseKindError = "Calabaza".parse::<MateKind>().unwrap_err();
                assert_eq!(
                    error.to_string(),
                    r#"Failed to parse "Calabaza" as MateKind"#
                );
            }

            #[test]
            fn should_distinguish_very_similar_abbreviations() {
                #[derive(kinded::Kinded)]
                enum Db {
                    MySql,
                    MySQL,
                }

                assert_eq!("MySql".parse::<DbKind>().unwrap(), DbKind::MySql);
                assert_eq!("MySQL".parse::<DbKind>().unwrap(), DbKind::MySQL);
            }
        }

        mod kind_trait {
            use crate::RoleKind;

            #[test]
            fn should_implement_kind_trait() {
                assert_eq!(
                    RoleKind::all(),
                    [RoleKind::Guest, RoleKind::User, RoleKind::Admin]
                )
            }
        }

        mod attrs {
            use crate::RoleKind;
            use alloc::string::ToString;
            use serde::{Deserialize, Serialize};
            use serde_json::json;

            #[test]
            fn should_apply_single_attr() {
                // RoleKind has serde(rename_all = "camelCase") applied
                let value = serde_json::to_value(&RoleKind::Guest).unwrap();
                assert_eq!(value, json!("guest"));
            }

            #[test]
            fn should_apply_multiple_attrs() {
                #[derive(kinded::Kinded, Serialize, Deserialize)]
                #[kinded(
                    derive(Serialize, Deserialize),
                    attrs(
                        serde(rename_all = "snake_case"),
                        doc = "This is a generated kind enum"
                    )
                )]
                enum Vehicle {
                    SportsCar,
                    PickupTruck,
                    MotorCycle,
                }

                // Test serialization with snake_case
                let value = serde_json::to_value(&VehicleKind::SportsCar).unwrap();
                assert_eq!(value, json!("sports_car"));

                let value = serde_json::to_value(&VehicleKind::PickupTruck).unwrap();
                assert_eq!(value, json!("pickup_truck"));

                // Test deserialization
                let kind: VehicleKind = serde_json::from_str(r#""motor_cycle""#).unwrap();
                assert_eq!(kind, VehicleKind::MotorCycle);
            }

            #[test]
            fn should_work_with_name_value_attr() {
                #[derive(kinded::Kinded)]
                #[kinded(attrs(doc = "A beverage kind"))]
                enum Beverage {
                    Water,
                    Juice,
                }

                // If it compiles, the doc attribute was applied correctly
                let _ = BeverageKind::Water;
            }

            #[test]
            fn should_combine_with_kind_attr() {
                #[derive(kinded::Kinded, Serialize)]
                #[kinded(
                    kind = AnimalType,
                    derive(Serialize),
                    attrs(serde(rename_all = "SCREAMING_SNAKE_CASE"))
                )]
                enum Animal {
                    DomesticCat,
                    WildDog,
                }

                let value = serde_json::to_value(&AnimalType::DomesticCat).unwrap();
                assert_eq!(value, json!("DOMESTIC_CAT"));

                let value = serde_json::to_value(&AnimalType::WildDog).unwrap();
                assert_eq!(value, json!("WILD_DOG"));
            }

            #[test]
            fn should_combine_with_display_attr() {
                #[derive(kinded::Kinded, Serialize)]
                #[kinded(
                    display = "kebab-case",
                    derive(Serialize),
                    attrs(serde(rename_all = "kebab-case"))
                )]
                enum Fruit {
                    GreenApple,
                    RedCherry,
                }

                // Display should use kebab-case
                assert_eq!(FruitKind::GreenApple.to_string(), "green-apple");

                // Serde should also use kebab-case
                let value = serde_json::to_value(&FruitKind::RedCherry).unwrap();
                assert_eq!(value, json!("red-cherry"));
            }

            #[test]
            fn should_support_deserialization() {
                #[derive(kinded::Kinded, Serialize, Deserialize, PartialEq, Debug)]
                #[kinded(derive(Serialize, Deserialize), attrs(serde(rename_all = "camelCase")))]
                enum Planet {
                    MilkyWayEarth,
                    RedMars,
                }

                // Serialize
                let json = serde_json::to_string(&PlanetKind::MilkyWayEarth).unwrap();
                assert_eq!(json, r#""milkyWayEarth""#);

                // Deserialize
                let kind: PlanetKind = serde_json::from_str(r#""redMars""#).unwrap();
                assert_eq!(kind, PlanetKind::RedMars);

                // Round-trip
                let original = PlanetKind::MilkyWayEarth;
                let json = serde_json::to_string(&original).unwrap();
                let restored: PlanetKind = serde_json::from_str(&json).unwrap();
                assert_eq!(original, restored);
            }
        }
    }

    #[test]
    fn should_provide_all_function_that_returns_iterator() {
        fn impl_iter(_: impl IntoIterator<Item = &'static RoleKind>) {}
        impl_iter(RoleKind::all());
    }
}

#[test]
fn should_allow_to_give_custom_name_kind_type() {
    #[derive(Kinded)]
    #[kinded(kind = SimpleDrink)]
    enum Drink {
        Tea(&'static str),
        Coffee(&'static str),
    }

    let green_tea = Drink::Tea("Green");
    assert_eq!(green_tea.kind(), SimpleDrink::Tea);
}

#[test]
fn should_allow_to_derive_custom_traits() {
    #[derive(Kinded)]
    #[kinded(derive(Hash, Eq, PartialOrd, Ord))]
    enum Drink {
        Tea(&'static str),
        Coffee(&'static str),
    }

    let mut drinks = alloc::collections::BTreeMap::new();
    drinks.insert(DrinkKind::Tea, 5);
}

#[test]
fn should_work_with_generics() {
    #[derive(Kinded)]
    enum Maybe<T> {
        Just(T),
        Nothing,
    }

    assert_eq!(Maybe::Just(13).kind(), MaybeKind::Just);
}

#[test]
fn should_work_with_lifetimes() {
    #[derive(Kinded)]
    enum Identifier<'a, I> {
        Name(&'a str),
        Id(I),
    }

    let identifier: Identifier<i32> = Identifier::Name("Xen");
    assert_eq!(identifier.kind(), IdentifierKind::Name);
}

mod const_kind {
    use kinded::Kinded;

    #[derive(Kinded)]
    enum Status {
        Active,
        Inactive,
        Pending(i32),
        Custom { value: i32 },
    }

    /// Test that kind() can be used in const context with unit variant
    const ACTIVE_KIND: StatusKind = Status::Active.kind();

    /// Test that kind() can be used in const context with unit variant (another)
    const INACTIVE_KIND: StatusKind = Status::Inactive.kind();

    #[test]
    fn should_work_in_const_context_unit_variant() {
        assert_eq!(ACTIVE_KIND, StatusKind::Active);
        assert_eq!(INACTIVE_KIND, StatusKind::Inactive);
    }

    #[test]
    fn should_work_in_const_fn() {
        const fn get_kind(status: &Status) -> StatusKind {
            status.kind()
        }

        const STATUS: Status = Status::Active;
        const KIND: StatusKind = get_kind(&STATUS);
        assert_eq!(KIND, StatusKind::Active);
    }

    #[test]
    fn should_work_in_const_match() {
        const fn is_active(status: &Status) -> bool {
            matches!(status.kind(), StatusKind::Active)
        }

        const RESULT: bool = is_active(&Status::Active);
        assert!(RESULT);
    }

    /// Test with generic enum
    #[derive(Kinded)]
    enum Maybe<T> {
        Just(T),
        Nothing,
    }

    const NOTHING_KIND: MaybeKind = Maybe::<i32>::Nothing.kind();

    #[test]
    fn should_work_with_generic_enum_in_const() {
        assert_eq!(NOTHING_KIND, MaybeKind::Nothing);
    }

    /// Test with custom kind name
    #[derive(Kinded)]
    #[kinded(kind = SimpleStatus)]
    enum ComplexStatus {
        Ok,
        Error(i32),
    }

    const OK_KIND: SimpleStatus = ComplexStatus::Ok.kind();

    #[test]
    fn should_work_with_custom_kind_name_in_const() {
        assert_eq!(OK_KIND, SimpleStatus::Ok);
    }
}

mod as_str {
    extern crate alloc;
    use alloc::string::ToString;
    use kinded::Kinded;

    #[derive(Kinded)]
    enum Drink {
        Mate,
        Coffee(&'static str),
        BlackTea { caffeine: bool },
    }

    #[test]
    fn should_return_original_variant_name_by_default() {
        assert_eq!(DrinkKind::Mate.as_str(), "Mate");
        assert_eq!(DrinkKind::Coffee.as_str(), "Coffee");
        assert_eq!(DrinkKind::BlackTea.as_str(), "BlackTea");
    }

    #[test]
    fn should_return_static_str() {
        fn receive_static_str(_: &'static str) {}
        receive_static_str(DrinkKind::Mate.as_str());
    }

    #[test]
    fn should_respect_display_case() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Beverage {
            HotMate,
            IcedCoffee,
        }

        assert_eq!(BeverageKind::HotMate.as_str(), "hot_mate");
        assert_eq!(BeverageKind::IcedCoffee.as_str(), "iced_coffee");
    }

    #[test]
    fn should_respect_rename() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Validator {
            NotEmpty,
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
        }

        assert_eq!(ValidatorKind::NotEmpty.as_str(), "not_empty");
        assert_eq!(ValidatorKind::LenUtf16Min.as_str(), "len_utf16_min");
    }

    #[test]
    fn should_match_display_output() {
        for kind in DrinkKind::all() {
            assert_eq!(kind.as_str(), kind.to_string());
        }
    }

    #[test]
    fn should_work_in_const_context() {
        const MATE_NAME: &str = DrinkKind::Mate.as_str();
        assert_eq!(MATE_NAME, "Mate");
    }

    #[test]
    fn should_work_when_display_is_skipped() {
        #[derive(Kinded)]
        #[kinded(skip_derive(Display))]
        enum Priority {
            Low,
            High,
        }

        assert_eq!(PriorityKind::Low.as_str(), "Low");
        assert_eq!(PriorityKind::High.as_str(), "High");
    }

    #[test]
    fn should_work_with_custom_kind_name() {
        #[derive(Kinded)]
        #[kinded(kind = SimpleDrink)]
        enum Cocktail {
            Mojito,
            PinaColada,
        }

        assert_eq!(SimpleDrink::Mojito.as_str(), "Mojito");
        assert_eq!(SimpleDrink::PinaColada.as_str(), "PinaColada");
    }
}

mod rename {
    extern crate alloc;
    use alloc::string::ToString;
    use kinded::Kinded;

    /// Test that rename overrides the Display output
    #[test]
    fn should_display_renamed_variant() {
        #[derive(Kinded)]
        enum Validator {
            NotEmpty,
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
        }

        assert_eq!(ValidatorKind::NotEmpty.to_string(), "NotEmpty");
        assert_eq!(ValidatorKind::LenUtf16Min.to_string(), "len_utf16_min");
    }

    /// Test that rename overrides the automatic case conversion
    #[test]
    fn should_override_display_case_with_rename() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Validator {
            NotEmpty,
            // Without rename, this would display as "len_utf_16_min" (with extra underscore)
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
        }

        assert_eq!(ValidatorKind::NotEmpty.to_string(), "not_empty");
        assert_eq!(ValidatorKind::LenUtf16Min.to_string(), "len_utf16_min");
    }

    /// Test that FromStr parses the renamed value
    #[test]
    fn should_parse_renamed_value() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Validator {
            NotEmpty,
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
        }

        // Parse the renamed value
        let kind: ValidatorKind = "len_utf16_min".parse().unwrap();
        assert_eq!(kind, ValidatorKind::LenUtf16Min);
    }

    /// Test that original variant name and alternatives still parse correctly
    #[test]
    fn should_still_parse_original_names() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Validator {
            NotEmpty,
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
        }

        // Original name should still work
        assert_eq!(
            "LenUtf16Min".parse::<ValidatorKind>().unwrap(),
            ValidatorKind::LenUtf16Min
        );

        // Alternative cases should also work
        assert_eq!(
            "len_utf_16_min".parse::<ValidatorKind>().unwrap(),
            ValidatorKind::LenUtf16Min
        );
        assert_eq!(
            "LEN_UTF_16_MIN".parse::<ValidatorKind>().unwrap(),
            ValidatorKind::LenUtf16Min
        );
    }

    /// Test rename with multiple renamed variants
    #[test]
    fn should_work_with_multiple_renames() {
        #[derive(Kinded)]
        #[kinded(display = "snake_case")]
        enum Validator {
            #[kinded(rename = "len_utf16_min")]
            LenUtf16Min,
            #[kinded(rename = "len_utf16_max")]
            LenUtf16Max,
            NotEmpty,
        }

        assert_eq!(ValidatorKind::LenUtf16Min.to_string(), "len_utf16_min");
        assert_eq!(ValidatorKind::LenUtf16Max.to_string(), "len_utf16_max");
        assert_eq!(ValidatorKind::NotEmpty.to_string(), "not_empty");

        assert_eq!(
            "len_utf16_min".parse::<ValidatorKind>().unwrap(),
            ValidatorKind::LenUtf16Min
        );
        assert_eq!(
            "len_utf16_max".parse::<ValidatorKind>().unwrap(),
            ValidatorKind::LenUtf16Max
        );
    }

    /// Test rename with variants that have data
    #[test]
    fn should_work_with_data_variants() {
        #[derive(Kinded)]
        enum Action {
            #[kinded(rename = "custom_action")]
            DoSomething(i32),
            #[kinded(rename = "other")]
            DoOther {
                value: i32,
            },
            Plain,
        }

        assert_eq!(ActionKind::DoSomething.to_string(), "custom_action");
        assert_eq!(ActionKind::DoOther.to_string(), "other");
        assert_eq!(ActionKind::Plain.to_string(), "Plain");

        assert_eq!(
            "custom_action".parse::<ActionKind>().unwrap(),
            ActionKind::DoSomething
        );
        assert_eq!("other".parse::<ActionKind>().unwrap(), ActionKind::DoOther);
    }
}

mod variant_attrs {
    extern crate alloc;
    use alloc::string::ToString;
    use kinded::Kinded;
    use serde::{Deserialize, Serialize};

    /// Test that a single attribute can be applied to a variant
    #[test]
    fn should_apply_single_attr_to_variant() {
        #[derive(Kinded)]
        #[kinded(derive(Default))]
        enum Priority {
            Low,
            #[kinded(attrs(default))]
            Medium,
            High,
        }

        assert_eq!(PriorityKind::default(), PriorityKind::Medium);
    }

    /// Test that multiple attributes can be applied to a variant
    #[test]
    fn should_apply_multiple_attrs_to_variant() {
        #[derive(Kinded, Serialize)]
        #[kinded(derive(Default, Serialize), attrs(serde(rename_all = "snake_case")))]
        enum Status {
            #[kinded(attrs(default, serde(rename = "waiting")))]
            Pending,
            Active,
            Done,
        }

        // Test default
        assert_eq!(StatusKind::default(), StatusKind::Pending);

        // Test serde rename on variant
        let json = serde_json::to_string(&StatusKind::Pending).unwrap();
        assert_eq!(json, r#""waiting""#);

        // Other variants should use enum-level rename_all
        let json = serde_json::to_string(&StatusKind::Active).unwrap();
        assert_eq!(json, r#""active""#);
    }

    /// Test attrs on multiple variants
    #[test]
    fn should_apply_attrs_to_multiple_variants() {
        #[derive(Kinded, Serialize)]
        #[kinded(derive(Serialize), attrs(serde(rename_all = "SCREAMING_SNAKE_CASE")))]
        enum Event {
            #[kinded(attrs(serde(rename = "UserLoggedIn")))]
            Login,
            #[kinded(attrs(serde(rename = "UserLoggedOut")))]
            Logout,
            // This one uses the enum-level rename_all
            SessionExpired,
        }

        assert_eq!(
            serde_json::to_string(&EventKind::Login).unwrap(),
            r#""UserLoggedIn""#
        );
        assert_eq!(
            serde_json::to_string(&EventKind::Logout).unwrap(),
            r#""UserLoggedOut""#
        );
        assert_eq!(
            serde_json::to_string(&EventKind::SessionExpired).unwrap(),
            r#""SESSION_EXPIRED""#
        );
    }

    /// Test combining variant attrs with rename
    #[test]
    fn should_combine_with_rename() {
        #[derive(Kinded, Serialize)]
        #[kinded(derive(Default, Serialize))]
        enum Level {
            #[kinded(rename = "low_level", attrs(default))]
            Low,
            Medium,
            High,
        }

        // Default should work
        assert_eq!(LevelKind::default(), LevelKind::Low);

        // Display should use rename
        assert_eq!(LevelKind::Low.to_string(), "low_level");
    }

    /// Test doc attribute on variants
    #[test]
    fn should_support_doc_attr() {
        #[derive(Kinded)]
        enum Color {
            #[kinded(attrs(doc = "The color red"))]
            Red,
            #[kinded(attrs(doc = "The color green"))]
            Green,
            Blue,
        }

        // If it compiles, the doc attributes were applied correctly
        let _ = ColorKind::Red;
        let _ = ColorKind::Green;
        let _ = ColorKind::Blue;
    }

    /// Test attrs on variants with data
    #[test]
    fn should_work_with_data_variants() {
        #[derive(Kinded)]
        #[kinded(derive(Default))]
        enum Container {
            #[kinded(attrs(default))]
            Empty,
            Single(i32),
            Multiple {
                items: i32,
            },
        }

        assert_eq!(ContainerKind::default(), ContainerKind::Empty);
    }

    /// Test deserialization with variant attrs
    #[test]
    fn should_support_deserialization_with_variant_attrs() {
        #[derive(Kinded, Serialize, Deserialize)]
        #[kinded(derive(Serialize, Deserialize))]
        enum Action {
            #[kinded(attrs(serde(rename = "create_new")))]
            Create,
            #[kinded(attrs(serde(rename = "read_existing")))]
            Read,
            Update,
            Delete,
        }

        // Serialize
        assert_eq!(
            serde_json::to_string(&ActionKind::Create).unwrap(),
            r#""create_new""#
        );

        // Deserialize
        let kind: ActionKind = serde_json::from_str(r#""create_new""#).unwrap();
        assert_eq!(kind, ActionKind::Create);

        let kind: ActionKind = serde_json::from_str(r#""read_existing""#).unwrap();
        assert_eq!(kind, ActionKind::Read);

        // Variants without attrs use default names
        let kind: ActionKind = serde_json::from_str(r#""Update""#).unwrap();
        assert_eq!(kind, ActionKind::Update);
    }
}

mod skip_derive {
    use super::*;

    mod skip_display {
        use super::*;

        #[derive(Kinded)]
        #[kinded(skip_derive(Display))]
        enum Priority {
            Low,
            High,
        }

        // Display is skipped, so we can't use format!("{}", kind)
        // but Debug should still work
        #[test]
        fn should_still_have_debug() {
            let kind = PriorityKind::Low;
            let debug_str = alloc::format!("{:?}", kind);
            assert_eq!(debug_str, "Low");
        }

        #[test]
        fn should_still_have_from_str() {
            use core::str::FromStr;
            let kind = PriorityKind::from_str("Low").unwrap();
            assert_eq!(kind, PriorityKind::Low);
        }

        #[test]
        fn should_still_have_clone_copy() {
            let kind = PriorityKind::Low;
            let cloned = kind.clone();
            let copied = kind;
            assert_eq!(cloned, copied);
        }
    }

    mod skip_from_str {
        use super::*;

        #[derive(Kinded)]
        #[kinded(skip_derive(FromStr))]
        enum Level {
            Info,
            Warn,
        }

        // FromStr is skipped, but Display should still work
        #[test]
        fn should_still_have_display() {
            let kind = LevelKind::Info;
            let display_str = alloc::format!("{}", kind);
            assert_eq!(display_str, "Info");
        }

        #[test]
        fn should_still_have_from() {
            let level = Level::Info;
            let kind: LevelKind = level.into();
            assert_eq!(kind, LevelKind::Info);
        }
    }

    mod skip_from {
        use super::*;

        #[derive(Kinded)]
        #[kinded(skip_derive(From))]
        enum Event {
            Click,
            Hover,
        }

        // From is skipped, but kind() method should still work
        #[test]
        fn should_still_have_kind_method() {
            let event = Event::Click;
            assert_eq!(event.kind(), EventKind::Click);
        }

        #[test]
        fn should_still_have_display() {
            let kind = EventKind::Click;
            let display_str = alloc::format!("{}", kind);
            assert_eq!(display_str, "Click");
        }

        #[test]
        fn should_still_have_from_str() {
            use core::str::FromStr;
            let kind = EventKind::from_str("Click").unwrap();
            assert_eq!(kind, EventKind::Click);
        }
    }

    mod skip_multiple_impl_traits {
        use super::*;

        #[derive(Kinded)]
        #[kinded(skip_derive(Display, FromStr, From))]
        enum Minimal {
            A,
            B,
        }

        #[test]
        fn should_still_have_debug() {
            let kind = MinimalKind::A;
            let debug_str = alloc::format!("{:?}", kind);
            assert_eq!(debug_str, "A");
        }

        #[test]
        fn should_still_have_partial_eq_eq() {
            assert_eq!(MinimalKind::A, MinimalKind::A);
            assert_ne!(MinimalKind::A, MinimalKind::B);
        }

        #[test]
        fn should_still_have_clone_copy() {
            let kind = MinimalKind::A;
            let cloned = kind.clone();
            let copied = kind;
            assert_eq!(cloned, copied);
        }

        #[test]
        fn should_still_have_kind_method() {
            let val = Minimal::A;
            assert_eq!(val.kind(), MinimalKind::A);
        }

        #[test]
        fn should_still_have_all_method() {
            assert_eq!(MinimalKind::all(), &[MinimalKind::A, MinimalKind::B]);
        }
    }

    mod skip_display_and_add_hash {
        use super::*;
        use core::hash::{Hash, Hasher};

        #[derive(Kinded)]
        #[kinded(skip_derive(Display), derive(Hash))]
        enum Token {
            Ident,
            Number,
        }

        #[test]
        fn should_have_hash() {
            // Verify Hash is implemented by using it
            struct DummyHasher(u64);
            impl Hasher for DummyHasher {
                fn finish(&self) -> u64 {
                    self.0
                }
                fn write(&mut self, bytes: &[u8]) {
                    for &b in bytes {
                        self.0 = self.0.wrapping_add(b as u64);
                    }
                }
            }

            let mut hasher = DummyHasher(0);
            TokenKind::Ident.hash(&mut hasher);
            let hash1 = hasher.finish();

            let mut hasher = DummyHasher(0);
            TokenKind::Number.hash(&mut hasher);
            let hash2 = hasher.finish();

            // Different variants should (likely) have different hashes
            assert_ne!(hash1, hash2);
        }

        #[test]
        fn should_still_have_from_str() {
            use core::str::FromStr;
            let kind = TokenKind::from_str("Ident").unwrap();
            assert_eq!(kind, TokenKind::Ident);
        }
    }
}

mod keep {
    extern crate alloc;
    use alloc::{string::ToString, vec, vec::Vec};
    use kinded::{Kind, Kinded};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Id(u32);

    impl Id {
        const fn new(id: u32) -> Self {
            Self(id)
        }
    }

    #[derive(Kinded)]
    enum Shape {
        Circle,
        Polygon {
            #[kinded(keep, default = 3)]
            sides: u32,
            points: Vec<u8>,
        },
        Star {
            #[kinded(keep)]
            tips: u32,
        },
        Custom(
            Vec<u8>,
            #[kinded(keep, default = Id::new(0))] Id,
            #[kinded(keep, default = true)] bool,
        ),
    }

    #[test]
    fn should_keep_named_field() {
        let polygon = Shape::Polygon {
            sides: 5,
            points: vec![],
        };
        assert_eq!(polygon.kind(), ShapeKind::Polygon { sides: 5 });
    }

    #[test]
    fn should_keep_unnamed_fields() {
        let custom = Shape::Custom(vec![], Id(7), false);
        assert_eq!(custom.kind(), ShapeKind::Custom(Id(7), false));
    }

    #[test]
    fn should_list_only_variants_with_defaults() {
        assert_eq!(
            ShapeKind::all(),
            [
                ShapeKind::Circle,
                ShapeKind::Polygon { sides: 3 },
                ShapeKind::Custom(Id(0), true),
            ]
        );
    }

    #[test]
    fn should_parse_listed_kinds_back() {
        for kind in ShapeKind::all() {
            assert_eq!(kind.to_string().parse::<ShapeKind>().unwrap(), *kind);
        }
    }

    #[test]
    fn should_display_variant_name_only() {
        assert_eq!(ShapeKind::Star { tips: 5 }.as_str(), "Star");
        assert_eq!(ShapeKind::Star { tips: 5 }.to_string(), "Star");
    }

    #[test]
    fn should_not_parse_variant_without_default() {
        assert!("Star".parse::<ShapeKind>().is_err());
        assert!("star".parse::<ShapeKind>().is_err());
    }

    #[test]
    fn should_not_parse_variant_without_default_as_similar_one() {
        #[derive(Kinded)]
        enum Similar {
            HTTPCode(#[kinded(keep)] u16),
            HttpCode,
        }

        assert!("HTTPCode".parse::<SimilarKind>().is_err());
        assert_eq!(
            "HttpCode".parse::<SimilarKind>().unwrap(),
            SimilarKind::HttpCode
        );
    }

    #[test]
    fn should_implement_kinded() {
        fn kind_and_count<T: Kinded>(value: &T) -> (T::Kind, usize)
        where
            T::Kind: 'static,
        {
            (value.kind(), <T::Kind as Kind>::all().len())
        }

        assert_eq!(
            kind_and_count(&Shape::Star { tips: 5 }),
            (ShapeKind::Star { tips: 5 }, 3)
        );
    }

    #[test]
    fn should_work_in_const_context() {
        const STAR: ShapeKind = {
            const SHAPE: &Shape = &Shape::Star { tips: 5 };
            SHAPE.kind()
        };
        assert_eq!(STAR, ShapeKind::Star { tips: 5 });
    }

    #[test]
    fn should_work_with_other_attributes_and_generics() {
        #[derive(Kinded)]
        #[kinded(kind = EventName, display = "snake_case", derive(Hash))]
        enum Event<'a, T> {
            #[kinded(rename = "pressed")]
            KeyDown {
                #[kinded(keep, default = 'a')]
                key: char,
                payload: &'a T,
            },
        }

        let event = Event::KeyDown {
            key: 'z',
            payload: &1,
        };
        assert_eq!(event.kind(), EventName::KeyDown { key: 'z' });
        assert_eq!(EventName::from(&event).to_string(), "pressed");
        assert_eq!(
            "pressed".parse::<EventName>().unwrap(),
            EventName::KeyDown { key: 'a' }
        );
    }
}
