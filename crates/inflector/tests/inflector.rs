use inflector::{
    camelize, camelize_lower, classify, dasherize, deconstantize, demodulize, foreign_key,
    humanize, ordinalize, parameterize, pluralize, singularize, tableize, titleize, underscore,
};

#[test]
fn pluralize_matches_activesupport_cases() {
    let cases = [
        ("search", "searches"),
        ("switch", "switches"),
        ("fix", "fixes"),
        ("box", "boxes"),
        ("process", "processes"),
        ("address", "addresses"),
        ("case", "cases"),
        ("stack", "stacks"),
        ("wish", "wishes"),
        ("fish", "fish"),
        ("jeans", "jeans"),
        ("funky jeans", "funky jeans"),
        ("my money", "my money"),
        ("category", "categories"),
        ("query", "queries"),
        ("ability", "abilities"),
        ("agency", "agencies"),
        ("movie", "movies"),
        ("archive", "archives"),
        ("index", "indices"),
        ("wife", "wives"),
        ("safe", "saves"),
        ("half", "halves"),
        ("move", "moves"),
        ("salesperson", "salespeople"),
        ("person", "people"),
        ("spokesman", "spokesmen"),
        ("man", "men"),
        ("woman", "women"),
        ("basis", "bases"),
        ("diagnosis", "diagnoses"),
        ("diagnosis_a", "diagnosis_as"),
        ("datum", "data"),
        ("medium", "media"),
        ("stadium", "stadia"),
        ("analysis", "analyses"),
        ("my_analysis", "my_analyses"),
        ("node_child", "node_children"),
        ("child", "children"),
        ("experience", "experiences"),
        ("day", "days"),
        ("comment", "comments"),
        ("foobar", "foobars"),
        ("newsletter", "newsletters"),
        ("old_news", "old_news"),
        ("news", "news"),
        ("series", "series"),
        ("miniseries", "miniseries"),
        ("species", "species"),
        ("quiz", "quizzes"),
        ("perspective", "perspectives"),
        ("ox", "oxen"),
        ("photo", "photos"),
        ("buffalo", "buffaloes"),
        ("tomato", "tomatoes"),
        ("dwarf", "dwarves"),
        ("elf", "elves"),
        ("information", "information"),
        ("equipment", "equipment"),
        ("bus", "buses"),
        ("status", "statuses"),
        ("status_code", "status_codes"),
        ("mouse", "mice"),
        ("louse", "lice"),
        ("house", "houses"),
        ("octopus", "octopi"),
        ("virus", "viri"),
        ("alias", "aliases"),
        ("portfolio", "portfolios"),
        ("vertex", "vertices"),
        ("matrix", "matrices"),
        ("matrix_fu", "matrix_fus"),
        ("axis", "axes"),
        ("taxi", "taxis"),
        ("testis", "testes"),
        ("crisis", "crises"),
        ("rice", "rice"),
        ("shoe", "shoes"),
        ("horse", "horses"),
        ("prize", "prizes"),
        ("edge", "edges"),
        ("database", "databases"),
        ("|ice", "|ices"),
        ("|ouse", "|ouses"),
        ("slice", "slices"),
        ("police", "police"),
        ("red_ball", "red_balls"),
        ("empty_", "empty_s"),
    ];
    for (singular, plural) in cases {
        assert_eq!(pluralize(singular), plural, "pluralize({singular:?})");
    }
    assert_eq!(pluralize(""), "");
}

#[test]
fn singularize_matches_activesupport_cases() {
    let cases = [
        ("searches", "search"),
        ("switches", "switch"),
        ("fixes", "fix"),
        ("boxes", "box"),
        ("processes", "process"),
        ("addresses", "address"),
        ("cases", "case"),
        ("stacks", "stack"),
        ("wishes", "wish"),
        ("fish", "fish"),
        ("jeans", "jeans"),
        ("funky jeans", "funky jeans"),
        ("my money", "my money"),
        ("categories", "category"),
        ("queries", "query"),
        ("abilities", "ability"),
        ("agencies", "agency"),
        ("movies", "movie"),
        ("archives", "archive"),
        ("indices", "index"),
        ("wives", "wife"),
        ("saves", "safe"),
        ("halves", "half"),
        ("moves", "move"),
        ("salespeople", "salesperson"),
        ("people", "person"),
        ("spokesmen", "spokesman"),
        ("men", "man"),
        ("women", "woman"),
        ("bases", "basis"),
        ("diagnoses", "diagnosis"),
        ("diagnosis_as", "diagnosis_a"),
        ("data", "datum"),
        ("media", "medium"),
        ("stadia", "stadium"),
        ("analyses", "analysis"),
        ("my_analyses", "my_analysis"),
        ("node_children", "node_child"),
        ("children", "child"),
        ("experiences", "experience"),
        ("days", "day"),
        ("comments", "comment"),
        ("foobars", "foobar"),
        ("newsletters", "newsletter"),
        ("old_news", "old_news"),
        ("news", "news"),
        ("series", "series"),
        ("miniseries", "miniseries"),
        ("species", "species"),
        ("quizzes", "quiz"),
        ("perspectives", "perspective"),
        ("oxen", "ox"),
        ("photos", "photo"),
        ("buffaloes", "buffalo"),
        ("tomatoes", "tomato"),
        ("dwarves", "dwarf"),
        ("elves", "elf"),
        ("information", "information"),
        ("equipment", "equipment"),
        ("buses", "bus"),
        ("statuses", "status"),
        ("status_codes", "status_code"),
        ("mice", "mouse"),
        ("lice", "louse"),
        ("houses", "house"),
        ("octopi", "octopus"),
        ("viri", "virus"),
        ("aliases", "alias"),
        ("portfolios", "portfolio"),
        ("vertices", "vertex"),
        ("matrices", "matrix"),
        ("matrix_fus", "matrix_fu"),
        ("axes", "axis"),
        ("taxis", "taxi"),
        ("testes", "testis"),
        ("crises", "crisis"),
        ("rice", "rice"),
        ("shoes", "shoe"),
        ("horses", "horse"),
        ("prizes", "prize"),
        ("edges", "edge"),
        ("databases", "database"),
        ("slices", "slice"),
        ("police", "police"),
        ("status", "status"),
        ("bus", "bus"),
        ("alias", "alias"),
        ("octopus", "octopus"),
        ("virus", "virus"),
        ("analysis", "analysis"),
        ("basis", "basis"),
        ("crisis", "crisis"),
        ("testis", "testis"),
        ("red_balls", "red_ball"),
        ("posts", "post"),
    ];
    for (plural, singular) in cases {
        assert_eq!(singularize(plural), singular, "singularize({plural:?})");
    }
    assert_eq!(singularize(""), "");
}

#[test]
fn irregular_round_trips() {
    for (singular, plural) in [
        ("person", "people"),
        ("man", "men"),
        ("child", "children"),
        ("sex", "sexes"),
        ("move", "moves"),
        ("zombie", "zombies"),
    ] {
        assert_eq!(pluralize(singular), plural);
        assert_eq!(singularize(plural), singular);
        let capitalized_singular = format!("{}{}", singular[..1].to_uppercase(), &singular[1..]);
        let capitalized_plural = format!("{}{}", plural[..1].to_uppercase(), &plural[1..]);
        assert_eq!(pluralize(&capitalized_singular), capitalized_plural);
        assert_eq!(singularize(&capitalized_plural), capitalized_singular);
    }
}

#[test]
fn uncountables_are_not_greedy() {
    for word in [
        "equipment",
        "information",
        "rice",
        "money",
        "species",
        "series",
        "fish",
        "sheep",
        "jeans",
        "police",
        "news",
    ] {
        assert_eq!(pluralize(word), word);
        assert_eq!(singularize(word), word);
    }
    assert_eq!(pluralize("my money"), "my money");
    assert_eq!(pluralize("some sheep"), "some sheep");
    assert_eq!(pluralize("newsletter"), "newsletters");
    assert_eq!(pluralize("shellfish"), "shellfishes");
}

#[test]
fn camelize_cases() {
    let cases = [
        ("product", "Product"),
        ("special_guest", "SpecialGuest"),
        ("application_controller", "ApplicationController"),
        ("area51_controller", "Area51Controller"),
        ("AppCDir", "AppCDir"),
        ("Accountsv2N2Test", "Accountsv2N2Test"),
        ("active_record", "ActiveRecord"),
        ("active_record/errors", "ActiveRecord::Errors"),
        ("admin/product", "Admin::Product"),
        (
            "users/commission/department",
            "Users::Commission::Department",
        ),
        ("Camel_Case", "CamelCase"),
        ("capital", "Capital"),
        ("Capital", "Capital"),
        ("HTMLTidy", "HTMLTidy"),
    ];
    for (input, expected) in cases {
        assert_eq!(camelize(input), expected, "camelize({input:?})");
    }
    assert_eq!(camelize(""), "");
}

#[test]
fn camelize_lower_cases() {
    let cases = [
        ("product", "product"),
        ("special_guest", "specialGuest"),
        ("application_controller", "applicationController"),
        ("area51_controller", "area51Controller"),
        ("active_record", "activeRecord"),
        ("active_record/errors", "activeRecord::Errors"),
        ("Capital", "capital"),
        ("capital", "capital"),
    ];
    for (input, expected) in cases {
        assert_eq!(camelize_lower(input), expected, "camelize_lower({input:?})");
    }
}

#[test]
fn underscore_cases() {
    let cases = [
        ("Product", "product"),
        ("SpecialGuest", "special_guest"),
        ("ApplicationController", "application_controller"),
        ("Area51Controller", "area51_controller"),
        ("AppCDir", "app_c_dir"),
        ("Accountsv2N2Test", "accountsv2_n2_test"),
        ("HTMLTidy", "html_tidy"),
        ("HTMLTidyGenerator", "html_tidy_generator"),
        ("FreeBSD", "free_bsd"),
        ("HTML", "html"),
        ("ForceXMLController", "force_xml_controller"),
        ("Admin::Product", "admin/product"),
        (
            "Users::Commission::Department",
            "users/commission/department",
        ),
        (
            "UsersSection::CommissionDepartment",
            "users_section/commission_department",
        ),
        ("ActiveRecord::Errors", "active_record/errors"),
        ("SSLError", "ssl_error"),
        ("puni_puni", "puni_puni"),
        ("puni-puni", "puni_puni"),
        ("", ""),
    ];
    for (input, expected) in cases {
        assert_eq!(underscore(input), expected, "underscore({input:?})");
    }
    assert_eq!(underscore("product"), "product");
}

#[test]
fn humanize_cases() {
    let cases = [
        ("employee_salary", "Employee salary"),
        ("employee_id", "Employee"),
        ("employee id", "Employee id"),
        ("employee id etc", "Employee id etc"),
        ("underground", "Underground"),
        ("_id", "Id"),
        ("_external_id", "External"),
        ("author_id", "Author"),
        ("first_name", "First name"),
        ("áÉÍÓÚ", "Áéíóú"),
        ("аБВГДЕ", "Абвгде"),
        ("", ""),
    ];
    for (input, expected) in cases {
        assert_eq!(humanize(input), expected, "humanize({input:?})");
    }
}

#[test]
fn titleize_cases() {
    let cases = [
        ("active_record", "Active Record"),
        ("ActiveRecord", "Active Record"),
        ("action web service", "Action Web Service"),
        ("Action Web Service", "Action Web Service"),
        ("Action web service", "Action Web Service"),
        ("actionwebservice", "Actionwebservice"),
        ("Actionwebservice", "Actionwebservice"),
        ("david's code", "David's Code"),
        ("David's code", "David's Code"),
        ("david's Code", "David's Code"),
        ("sgt. pepper's", "Sgt. Pepper's"),
        ("i've just seen a face", "I've Just Seen A Face"),
        ("maybe you'll be there", "Maybe You'll Be There"),
        ("¿por qué?", "¿Por Qué?"),
        ("über ñoño", "Über Ñoño"),
        ("Fred’s", "Fred’s"),
        ("Fred`s", "Fred`s"),
        ("this was 'fake news'", "This Was 'Fake News'"),
        ("new name(s)", "New Name(s)"),
        ("new (names)", "New (Names)"),
        ("their (mis)deeds", "Their (Mis)deeds"),
        ("man from the boondocks", "Man From The Boondocks"),
        ("x-men: the last stand", "X Men: The Last Stand"),
        ("TheManWithoutAPast", "The Man Without A Past"),
        ("raiders_of_the_lost_ark", "Raiders Of The Lost Ark"),
        (
            "this is a string ending with id",
            "This Is A String Ending With Id",
        ),
        ("", ""),
    ];
    for (input, expected) in cases {
        assert_eq!(titleize(input), expected, "titleize({input:?})");
    }
}

#[test]
fn tableize_classify_and_foreign_key_cases() {
    let table_cases = [
        ("RawScaledScorer", "raw_scaled_scorers"),
        ("egg_and_ham", "egg_and_hams"),
        ("fancyCategory", "fancy_categories"),
        ("PrimarySpokesman", "primary_spokesmen"),
        ("NodeChild", "node_children"),
        ("Calculu", "calculus"),
        ("ham_and_egg", "ham_and_eggs"),
    ];
    for (class_name, table_name) in table_cases {
        assert_eq!(tableize(class_name), table_name, "tableize({class_name:?})");
    }

    let classify_cases = [
        ("egg_and_hams", "EggAndHam"),
        ("posts", "Post"),
        ("admin/posts", "Admin::Post"),
        ("schema.foo_bar", "FooBar"),
        ("table_prefix.egg_and_hams", "EggAndHam"),
        ("primary_spokesmen", "PrimarySpokesman"),
        ("node_children", "NodeChild"),
        ("calculus", "Calculu"),
        ("raw_scaled_scorers", "RawScaledScorer"),
        ("ham_and_eggs", "HamAndEgg"),
    ];
    for (table_name, class_name) in classify_cases {
        assert_eq!(classify(table_name), class_name, "classify({table_name:?})");
    }

    let fk_cases = [
        ("Message", "message_id"),
        ("Admin::Post", "post_id"),
        ("Admin::PostComment", "post_comment_id"),
        ("Person", "person_id"),
        ("MyApplication::Billing::Account", "account_id"),
    ];
    for (class_name, key) in fk_cases {
        assert_eq!(foreign_key(class_name), key, "foreign_key({class_name:?})");
    }
}

#[test]
fn module_and_dash_helpers() {
    assert_eq!(dasherize("street"), "street");
    assert_eq!(dasherize("street_address"), "street-address");
    assert_eq!(dasherize("person_street_address"), "person-street-address");
    for underscored in ["street", "street_address", "person_street_address"] {
        assert_eq!(underscore(&dasherize(underscored)), underscored);
    }

    assert_eq!(demodulize("MyApplication::Billing::Account"), "Account");
    assert_eq!(demodulize("Account"), "Account");
    assert_eq!(demodulize("::Account"), "Account");
    assert_eq!(demodulize(""), "");

    assert_eq!(
        deconstantize("MyApplication::Billing::Account"),
        "MyApplication::Billing"
    );
    assert_eq!(
        deconstantize("::MyApplication::Billing::Account"),
        "::MyApplication::Billing"
    );
    assert_eq!(deconstantize("MyApplication::Billing"), "MyApplication");
    assert_eq!(deconstantize("::MyApplication::Billing"), "::MyApplication");
    assert_eq!(deconstantize("Account"), "");
    assert_eq!(deconstantize("::Account"), "");
    assert_eq!(deconstantize(""), "");
}

#[test]
fn parameterize_cases() {
    let cases = [
        ("Donald E. Knuth", "-", "donald-e-knuth"),
        (
            "Random text with *(bad)* characters",
            "-",
            "random-text-with-bad-characters",
        ),
        ("Allow_Under_Scores", "-", "allow-under-scores"),
        ("Allow_Under_Scores", "_", "allow_under_scores"),
        ("Trailing bad characters!@#", "-", "trailing-bad-characters"),
        ("!@#Leading bad characters", "-", "leading-bad-characters"),
        ("Squeeze   separators", "-", "squeeze-separators"),
        ("Test with + sign", "-", "test-with-sign"),
        ("With-some-dashes", "-", "with-some-dashes"),
        ("With-some-dashes", "_", "with_some_dashes"),
        ("Café Münster", "_", "cafe_munster"),
        ("Café Münster", "-", "cafe-munster"),
        ("Malmö", "-", "malmo"),
        ("Garçons", "-", "garcons"),
        ("Ærøskøbing", "-", "aeroskobing"),
        ("Aßlar", "-", "asslar"),
        ("foo bar", "", "foobar"),
        ("Donald E. Knuth", "", "donaldeknuth"),
        ("Donald E. Knuth", "::", "donald::e::knuth"),
        ("--Hello--World--", "-", "hello-world"),
        ("!!!", "-", ""),
        ("", "-", ""),
        ("___", "_", ""),
    ];
    for (input, separator, expected) in cases {
        assert_eq!(
            parameterize(input, separator),
            expected,
            "parameterize({input:?}, {separator:?})"
        );
    }
}

#[test]
fn ordinalize_cases() {
    let cases = [
        (0, "0th"),
        (1, "1st"),
        (2, "2nd"),
        (3, "3rd"),
        (4, "4th"),
        (10, "10th"),
        (11, "11th"),
        (12, "12th"),
        (13, "13th"),
        (14, "14th"),
        (20, "20th"),
        (21, "21st"),
        (22, "22nd"),
        (23, "23rd"),
        (24, "24th"),
        (100, "100th"),
        (101, "101st"),
        (102, "102nd"),
        (103, "103rd"),
        (111, "111th"),
        (112, "112th"),
        (113, "113th"),
        (1000, "1000th"),
        (1001, "1001st"),
        (-1, "-1st"),
        (-2, "-2nd"),
        (-3, "-3rd"),
        (-11, "-11th"),
        (-12, "-12th"),
        (-13, "-13th"),
        (-21, "-21st"),
        (-100, "-100th"),
        (-1001, "-1001st"),
    ];
    for (number, expected) in cases {
        assert_eq!(ordinalize(number), expected, "ordinalize({number})");
    }
}

#[test]
fn case_is_preserved_tidily() {
    assert_eq!(pluralize("Category"), "Categories");
    assert_eq!(pluralize("Person"), "People");
    assert_eq!(pluralize("Box"), "Boxes");
    assert_eq!(pluralize("SEARCH"), "SEARCHES");
    assert_eq!(singularize("Categories"), "Category");
    assert_eq!(singularize("People"), "Person");
    assert_eq!(singularize("Boxes"), "Box");
    assert_eq!(singularize("MATRICES"), "MATRIX");
    assert_eq!(pluralize("Mouse"), "Mice");
    assert_eq!(singularize("Mice"), "Mouse");
}

#[test]
fn output_is_owned_and_input_untouched() {
    let input = String::from("category");
    let plural = pluralize(&input);
    assert_eq!(input, "category");
    assert_eq!(plural, "categories");
    let owned: String = tableize("fancyCategory");
    assert_eq!(owned, "fancy_categories");
}

#[test]
fn extra_edge_cases_are_stable() {
    assert_eq!(camelize(""), "");
    assert_eq!(camelize_lower(""), "");
    assert_eq!(underscore(""), "");
    assert_eq!(humanize(""), "");
    assert_eq!(titleize(""), "");
    assert_eq!(pluralize("Café"), "Cafés");
    assert_eq!(singularize("Cafés"), "Café");
    assert_eq!(tableize("Person"), "people");
    assert_eq!(classify("schema.people"), "Person");
    assert_eq!(ordinalize(i64::MAX), "9223372036854775807th");
    assert_eq!(ordinalize(i64::MIN), "-9223372036854775808th");
    assert_eq!(humanize("__id"), "Id");
    assert_eq!(parameterize("!!!", ""), "");
}
