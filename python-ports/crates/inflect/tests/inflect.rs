use inflect::{
    camelize, classify, dasherize, humanize, ordinalize, parameterize, pluralize, singularize,
    tableize, titleize, underscore,
};

#[test]
fn pluralize_irregulars() {
    assert_eq!(pluralize("person"), "people");
    assert_eq!(pluralize("man"), "men");
    assert_eq!(pluralize("human"), "humans");
    assert_eq!(pluralize("child"), "children");
    assert_eq!(pluralize("sex"), "sexes");
    assert_eq!(pluralize("move"), "moves");
    assert_eq!(pluralize("zombie"), "zombies");
    assert_eq!(pluralize("mouse"), "mice");
    assert_eq!(pluralize("louse"), "lice");
    assert_eq!(pluralize("ox"), "oxen");
    assert_eq!(pluralize("quiz"), "quizzes");
    assert_eq!(pluralize("goose"), "geese");
    assert_eq!(pluralize("mongoose"), "mongooses");
    assert_eq!(pluralize("foot"), "feet");
    assert_eq!(pluralize("cow"), "kine");
    assert_eq!(pluralize("Cow"), "Kine");
    assert_eq!(pluralize("woman"), "women");
    // Irregular plurals stay stable.
    assert_eq!(pluralize("people"), "people");
    assert_eq!(pluralize("children"), "children");
    assert_eq!(pluralize("oxen"), "oxen");
    assert_eq!(pluralize("mice"), "mice");
    assert_eq!(pluralize("lice"), "lice");
    assert_eq!(pluralize("geese"), "geese");
    assert_eq!(pluralize("mongooses"), "mongooses");
    assert_eq!(pluralize("feet"), "feet");
    assert_eq!(pluralize("kine"), "kine");
    assert_eq!(pluralize("Kine"), "Kine");
}

#[test]
fn pluralize_regular_rules() {
    // consonant + y -> ies; vowel + y -> s
    assert_eq!(pluralize("city"), "cities");
    assert_eq!(pluralize("category"), "categories");
    assert_eq!(pluralize("lady"), "ladies");
    assert_eq!(pluralize("story"), "stories");
    assert_eq!(pluralize("boy"), "boys");
    assert_eq!(pluralize("day"), "days");
    assert_eq!(pluralize("key"), "keys");
    assert_eq!(pluralize("toy"), "toys");
    // x, ch, ss, sh -> es
    assert_eq!(pluralize("box"), "boxes");
    assert_eq!(pluralize("church"), "churches");
    assert_eq!(pluralize("class"), "classes");
    assert_eq!(pluralize("wish"), "wishes");
    assert_eq!(pluralize("kiss"), "kisses");
    assert_eq!(pluralize("glass"), "glasses");
    // f/fe -> ves and the excluded ff case
    assert_eq!(pluralize("wolf"), "wolves");
    assert_eq!(pluralize("calf"), "calves");
    assert_eq!(pluralize("scarf"), "scarves");
    assert_eq!(pluralize("shelf"), "shelves");
    assert_eq!(pluralize("knife"), "knives");
    assert_eq!(pluralize("wife"), "wives");
    assert_eq!(pluralize("life"), "lives");
    assert_eq!(pluralize("giraffe"), "giraffes");
    // -sis -> -ses, -(t|i)um -> -(t|i)a, -(t|i)a stays
    assert_eq!(pluralize("analysis"), "analyses");
    assert_eq!(pluralize("crisis"), "crises");
    assert_eq!(pluralize("thesis"), "theses");
    assert_eq!(pluralize("hypothesis"), "hypotheses");
    assert_eq!(pluralize("axis"), "axes");
    assert_eq!(pluralize("testis"), "testes");
    assert_eq!(pluralize("basis"), "bases");
    assert_eq!(pluralize("datum"), "data");
    assert_eq!(pluralize("medium"), "media");
    assert_eq!(pluralize("bacterium"), "bacteria");
    assert_eq!(pluralize("data"), "data");
    assert_eq!(pluralize("media"), "media");
    // -o -> -oes for the listed stems; other -o words just get s
    assert_eq!(pluralize("potato"), "potatoes");
    assert_eq!(pluralize("tomato"), "tomatoes");
    assert_eq!(pluralize("buffalo"), "buffaloes");
    assert_eq!(pluralize("radio"), "radios");
    // bus, aliases, -gas
    assert_eq!(pluralize("bus"), "buses");
    assert_eq!(pluralize("alias"), "aliases");
    assert_eq!(pluralize("bias"), "biases");
    assert_eq!(pluralize("atlas"), "atlases");
    assert_eq!(pluralize("status"), "statuses");
    assert_eq!(pluralize("gas"), "gases");
    assert_eq!(pluralize("natural_gas"), "natural_gases");
    assert_eq!(pluralize("biogas"), "biogas");
    // octopus/virus, matrix/index/vertex, hive, passerby
    assert_eq!(pluralize("octopus"), "octopi");
    assert_eq!(pluralize("virus"), "viri");
    assert_eq!(pluralize("octopi"), "octopi");
    assert_eq!(pluralize("viri"), "viri");
    assert_eq!(pluralize("CamelOctopus"), "CamelOctopi");
    assert_eq!(pluralize("matrix"), "matrices");
    assert_eq!(pluralize("vertex"), "vertices");
    assert_eq!(pluralize("index"), "indices");
    assert_eq!(pluralize("hive"), "hives");
    assert_eq!(pluralize("passerby"), "passersby");
    assert_eq!(pluralize("passersby"), "passersby");
    // default: add s; words already ending in s are stable
    assert_eq!(pluralize("cat"), "cats");
    assert_eq!(pluralize("cats"), "cats");
    assert_eq!(pluralize("red_ball"), "red_balls");
    assert_eq!(pluralize("big city"), "big cities");
    assert_eq!(pluralize(""), "");
}

#[test]
fn pluralize_uncountables() {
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
        "pasta",
        "diabetes",
    ] {
        assert_eq!(pluralize(word), word, "pluralize({word})");
        assert_eq!(
            pluralize(&word.to_uppercase()),
            word.to_uppercase(),
            "pluralize upper({word})"
        );
    }
    assert_eq!(pluralize("Sheep"), "Sheep");
}

#[test]
fn pluralize_preserves_case() {
    assert_eq!(pluralize("Person"), "People");
    assert_eq!(pluralize("Child"), "Children");
    assert_eq!(pluralize("City"), "Cities");
    assert_eq!(pluralize("Ox"), "Oxen");
    assert_eq!(pluralize("Quiz"), "Quizzes");
    assert_eq!(pluralize("Mouse"), "Mice");
    assert_eq!(pluralize("Analysis"), "Analyses");
    assert_eq!(pluralize("Cats"), "Cats");
    assert_eq!(pluralize("CAT"), "CATs");
    assert_eq!(pluralize("Human"), "Humans");
    assert_eq!(pluralize("Zombie"), "Zombies");
}

#[test]
fn singularize_irregulars() {
    assert_eq!(singularize("people"), "person");
    assert_eq!(singularize("People"), "Person");
    assert_eq!(singularize("children"), "child");
    assert_eq!(singularize("mice"), "mouse");
    assert_eq!(singularize("lice"), "louse");
    assert_eq!(singularize("oxen"), "ox");
    assert_eq!(singularize("quizzes"), "quiz");
    assert_eq!(singularize("men"), "man");
    assert_eq!(singularize("women"), "woman");
    assert_eq!(singularize("humans"), "human");
    assert_eq!(singularize("moves"), "move");
    assert_eq!(singularize("zombies"), "zombie");
    assert_eq!(singularize("sexes"), "sex");
    assert_eq!(singularize("geese"), "goose");
    assert_eq!(singularize("mongooses"), "mongoose");
    assert_eq!(singularize("feet"), "foot");
    assert_eq!(singularize("kine"), "cow");
    assert_eq!(singularize("Kine"), "Cow");
}

#[test]
fn singularize_regular_rules() {
    assert_eq!(singularize("matrices"), "matrix");
    assert_eq!(singularize("vertices"), "vertex");
    assert_eq!(singularize("indices"), "index");
    assert_eq!(singularize("statuses"), "status");
    assert_eq!(singularize("databases"), "database");
    assert_eq!(singularize("analyses"), "analysis");
    assert_eq!(singularize("categories"), "category");
    assert_eq!(singularize("cats"), "cat");
    assert_eq!(singularize("cities"), "city");
    assert_eq!(singularize("passersby"), "passerby");
    assert_eq!(singularize("axes"), "axis");
    assert_eq!(singularize("axis"), "axis");
    assert_eq!(singularize("crises"), "crisis");
    assert_eq!(singularize("testes"), "testis");
    assert_eq!(singularize("testis"), "testis");
    assert_eq!(singularize("shoes"), "shoe");
    assert_eq!(singularize("potatoes"), "potato");
    assert_eq!(singularize("tomatoes"), "tomato");
    assert_eq!(singularize("buffaloes"), "buffalo");
    assert_eq!(singularize("buses"), "bus");
    assert_eq!(singularize("bus"), "bus");
    assert_eq!(singularize("boxes"), "box");
    assert_eq!(singularize("churches"), "church");
    assert_eq!(singularize("classes"), "class");
    assert_eq!(singularize("wishes"), "wish");
    assert_eq!(singularize("movies"), "movie");
    assert_eq!(singularize("wolves"), "wolf");
    assert_eq!(singularize("scarves"), "scarf");
    assert_eq!(singularize("calves"), "calf");
    assert_eq!(singularize("knives"), "knife");
    assert_eq!(singularize("wives"), "wife");
    assert_eq!(singularize("lives"), "life");
    assert_eq!(singularize("reserves"), "reserve");
    assert_eq!(singularize("tives"), "tive");
    assert_eq!(singularize("hives"), "hive");
    assert_eq!(singularize("theses"), "thesis");
    assert_eq!(singularize("thesis"), "thesis");
    assert_eq!(singularize("hypotheses"), "hypothesis");
    assert_eq!(singularize("synopses"), "synopsis");
    assert_eq!(singularize("prognoses"), "prognosis");
    assert_eq!(singularize("parentheses"), "parenthesis");
    assert_eq!(singularize("diagnoses"), "diagnosis");
    assert_eq!(singularize("analyses"), "analysis");
    assert_eq!(singularize("bases"), "basis");
    assert_eq!(singularize("basis"), "basis");
    assert_eq!(singularize("aliases"), "alias");
    assert_eq!(singularize("alias"), "alias");
    assert_eq!(singularize("statuses"), "status");
    assert_eq!(singularize("status"), "status");
    assert_eq!(singularize("biases"), "bias");
    assert_eq!(singularize("atlases"), "atlas");
    assert_eq!(singularize("gases"), "gas");
    assert_eq!(singularize("gas"), "gas");
    assert_eq!(singularize("natural_gases"), "natural_gas");
    assert_eq!(singularize("natural_gas"), "natural_gas");
    assert_eq!(singularize("octopi"), "octopus");
    assert_eq!(singularize("viri"), "virus");
    assert_eq!(singularize("octopus"), "octopus");
    assert_eq!(singularize("data"), "datum");
    assert_eq!(singularize("media"), "medium");
    assert_eq!(singularize("series"), "series");
    assert_eq!(singularize("class"), "class");
    assert_eq!(singularize("passerby"), "passerby");
    assert_eq!(singularize(""), "");
}

#[test]
fn singularize_uncountables() {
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
        "pasta",
        "diabetes",
    ] {
        assert_eq!(singularize(word), word, "singularize({word})");
        assert_eq!(
            singularize(&word.to_uppercase()),
            word.to_uppercase(),
            "singularize upper({word})"
        );
    }
    assert_eq!(singularize("Sheep"), "Sheep");
}

#[test]
fn singularize_preserves_case() {
    assert_eq!(singularize("People"), "Person");
    assert_eq!(singularize("Children"), "Child");
    assert_eq!(singularize("Matrices"), "Matrix");
    assert_eq!(singularize("Indices"), "Index");
    assert_eq!(singularize("Categories"), "Category");
    assert_eq!(singularize("Cities"), "City");
    assert_eq!(singularize("Wolves"), "Wolf");
    assert_eq!(singularize("Databases"), "Database");
}

#[test]
fn pluralize_singularize_round_trips() {
    let pairs = [
        ("person", "people"),
        ("man", "men"),
        ("human", "humans"),
        ("child", "children"),
        ("sex", "sexes"),
        ("move", "moves"),
        ("zombie", "zombies"),
        ("goose", "geese"),
        ("mongoose", "mongooses"),
        ("foot", "feet"),
        ("cow", "kine"),
        ("mouse", "mice"),
        ("louse", "lice"),
        ("ox", "oxen"),
        ("quiz", "quizzes"),
        ("matrix", "matrices"),
        ("vertex", "vertices"),
        ("index", "indices"),
        ("analysis", "analyses"),
        ("crisis", "crises"),
        ("thesis", "theses"),
        ("hypothesis", "hypotheses"),
        ("axis", "axes"),
        ("testis", "testes"),
        ("basis", "bases"),
        ("diagnosis", "diagnoses"),
        ("parenthesis", "parentheses"),
        ("synopsis", "synopses"),
        ("prognosis", "prognoses"),
        ("city", "cities"),
        ("category", "categories"),
        ("wolf", "wolves"),
        ("calf", "calves"),
        ("scarf", "scarves"),
        ("knife", "knives"),
        ("wife", "wives"),
        ("life", "lives"),
        ("potato", "potatoes"),
        ("tomato", "tomatoes"),
        ("buffalo", "buffaloes"),
        ("bus", "buses"),
        ("alias", "aliases"),
        ("status", "statuses"),
        ("bias", "biases"),
        ("atlas", "atlases"),
        ("gas", "gases"),
        ("octopus", "octopi"),
        ("virus", "viri"),
        ("movie", "movies"),
        ("shoe", "shoes"),
        ("hive", "hives"),
        ("reserve", "reserves"),
        ("database", "databases"),
        ("datum", "data"),
        ("medium", "media"),
        ("passerby", "passersby"),
        ("cat", "cats"),
        ("tree", "trees"),
        ("day", "days"),
        ("boy", "boys"),
        ("box", "boxes"),
        ("church", "churches"),
        ("class", "classes"),
        ("wish", "wishes"),
    ];
    for (singular, plural) in pairs {
        assert_eq!(pluralize(singular), plural, "pluralize({singular})");
        assert_eq!(singularize(plural), singular, "singularize({plural})");
        assert_eq!(
            pluralize(plural),
            plural,
            "pluralize stays plural({plural})"
        );
    }
}

#[test]
fn camelize_cases() {
    assert_eq!(camelize("active_record", true), "ActiveRecord");
    assert_eq!(camelize("active_record", false), "activeRecord");
    assert_eq!(
        camelize("active_record/errors", true),
        "ActiveRecord::Errors"
    );
    assert_eq!(
        camelize("active_record/errors", false),
        "activeRecord::Errors"
    );
    assert_eq!(camelize("active record", true), "ActiveRecord");
    assert_eq!(camelize("active record", false), "activeRecord");
    assert_eq!(camelize("device_type", true), "DeviceType");
    assert_eq!(camelize("device_type", false), "deviceType");
    assert_eq!(camelize("admin/posts", true), "Admin::Posts");
    assert_eq!(camelize("", true), "");
    assert_eq!(camelize("", false), "");
    assert_eq!(camelize("ActiveRecord", true), "ActiveRecord");
    assert_eq!(camelize("ActiveRecord", false), "activeRecord");
    assert_eq!(camelize("activeRecord", false), "activeRecord");
    assert_eq!(camelize("v2_api", true), "V2Api");
    assert_eq!(camelize("a_b_c", true), "ABC");
    assert_eq!(camelize("a__b", true), "A_b");
    assert_eq!(camelize("trailing_", true), "Trailing_");
    assert_eq!(camelize("_leading", true), "Leading");
    assert_eq!(camelize("single", true), "Single");
}

#[test]
fn underscore_cases() {
    assert_eq!(underscore("ActiveRecord::Errors"), "active_record/errors");
    assert_eq!(underscore("HTMLTidy"), "html_tidy");
    assert_eq!(underscore("SSLError"), "ssl_error");
    assert_eq!(underscore("DeviceType"), "device_type");
    assert_eq!(underscore("ActiveRecord"), "active_record");
    assert_eq!(underscore("puni_puni"), "puni_puni");
    assert_eq!(underscore("puni-puni"), "puni_puni");
    assert_eq!(underscore("IOError"), "io_error");
    assert_eq!(underscore("JSON2XML"), "json2_xml");
    assert_eq!(underscore("abc123Def"), "abc123_def");
    assert_eq!(underscore("HTML"), "html");
    assert_eq!(underscore("CamelCase"), "camel_case");
    assert_eq!(underscore("already_snake"), "already_snake");
    assert_eq!(underscore(""), "");
}

#[test]
fn dasherize_cases() {
    assert_eq!(dasherize("puni_puni"), "puni-puni");
    assert_eq!(dasherize("not_dashed_yet"), "not-dashed-yet");
    assert_eq!(dasherize("nochange"), "nochange");
    assert_eq!(dasherize(""), "");
}

#[test]
fn humanize_cases() {
    assert_eq!(humanize("employee_salary"), "Employee salary");
    assert_eq!(humanize("author_id"), "Author");
    assert_eq!(humanize("_id"), "Id");
    assert_eq!(humanize("__id__"), "Id");
    assert_eq!(humanize("_author_id"), "Author");
    assert_eq!(humanize("_author_id_"), "Author");
    assert_eq!(humanize("author_id_"), "Author");
    assert_eq!(humanize("single"), "Single");
    assert_eq!(humanize("foo_bar_baz"), "Foo bar baz");
    assert_eq!(humanize("HTMLTidy"), "Htmltidy");
    assert_eq!(humanize(""), "");
    assert_eq!(humanize("__"), "");
}

#[test]
fn titleize_cases() {
    assert_eq!(titleize("man from the boondocks"), "Man From The Boondocks");
    assert_eq!(titleize("x-men: the last stand"), "X Men: The Last Stand");
    assert_eq!(
        titleize("raiders_of_the_lost_ark"),
        "Raiders Of The Lost Ark"
    );
    assert_eq!(titleize("TheManWithoutAPast"), "The Man Without A Past");
    assert_eq!(titleize("2ND PART"), "2nd Part");
    assert_eq!(titleize("one_two"), "One Two");
    assert_eq!(titleize("hello"), "Hello");
    assert_eq!(titleize("don't stop"), "Don't Stop");
    assert_eq!(titleize(""), "");
}

#[test]
fn tableize_and_classify_cases() {
    assert_eq!(tableize("RawScaledScorer"), "raw_scaled_scorers");
    assert_eq!(tableize("egg_and_ham"), "egg_and_hams");
    assert_eq!(tableize("fancyCategory"), "fancy_categories");
    assert_eq!(tableize("Post"), "posts");
    assert_eq!(tableize("Person"), "people");
    assert_eq!(tableize("Admin::Post"), "admin/posts");
    assert_eq!(classify("egg_and_hams"), "EggAndHam");
    assert_eq!(classify("posts"), "Post");
    assert_eq!(classify("admin/posts"), "Admin::Post");
    assert_eq!(classify("people"), "Person");
    assert_eq!(classify("raw_scaled_scorers"), "RawScaledScorer");
    assert_eq!(classify("fancy_categories"), "FancyCategory");
    assert_eq!(classify("categories"), "Category");
    assert_eq!(classify("statuses"), "Status");
    assert_eq!(classify("databases"), "Database");
}

#[test]
fn ordinalize_cases() {
    assert_eq!(ordinalize("0"), "0th");
    assert_eq!(ordinalize("1"), "1st");
    assert_eq!(ordinalize("2"), "2nd");
    assert_eq!(ordinalize("3"), "3rd");
    assert_eq!(ordinalize("4"), "4th");
    assert_eq!(ordinalize("5"), "5th");
    assert_eq!(ordinalize("10"), "10th");
    assert_eq!(ordinalize("11"), "11th");
    assert_eq!(ordinalize("12"), "12th");
    assert_eq!(ordinalize("13"), "13th");
    assert_eq!(ordinalize("14"), "14th");
    assert_eq!(ordinalize("20"), "20th");
    assert_eq!(ordinalize("21"), "21st");
    assert_eq!(ordinalize("22"), "22nd");
    assert_eq!(ordinalize("23"), "23rd");
    assert_eq!(ordinalize("24"), "24th");
    assert_eq!(ordinalize("100"), "100th");
    assert_eq!(ordinalize("101"), "101st");
    assert_eq!(ordinalize("102"), "102nd");
    assert_eq!(ordinalize("111"), "111th");
    assert_eq!(ordinalize("112"), "112th");
    assert_eq!(ordinalize("113"), "113th");
    assert_eq!(ordinalize("1001"), "1001st");
    assert_eq!(ordinalize("1002"), "1002nd");
    assert_eq!(ordinalize("1003"), "1003rd");
    assert_eq!(ordinalize("-1"), "-1st");
    assert_eq!(ordinalize("-2"), "-2nd");
    assert_eq!(ordinalize("-3"), "-3rd");
    assert_eq!(ordinalize("-4"), "-4th");
    assert_eq!(ordinalize("-11"), "-11th");
    assert_eq!(ordinalize("-12"), "-12th");
    assert_eq!(ordinalize("-13"), "-13th");
    assert_eq!(ordinalize("-21"), "-21st");
    assert_eq!(ordinalize("-1021"), "-1021st");
    assert_eq!(ordinalize("abc"), "abc");
    assert_eq!(ordinalize("abc1"), "abc1st");
    assert_eq!(ordinalize("abc2"), "abc2nd");
    assert_eq!(ordinalize("abc11"), "abc11th");
    assert_eq!(ordinalize("abc01"), "abc01st");
    assert_eq!(ordinalize("chapter 2"), "chapter 2nd");
    assert_eq!(ordinalize("v1.2"), "v1.2nd");
    assert_eq!(ordinalize("1st"), "1st");
    assert_eq!(ordinalize(""), "");
    assert_eq!(
        ordinalize("123456789012345678901234567890"),
        "123456789012345678901234567890th"
    );
}

#[test]
fn parameterize_cases() {
    assert_eq!(parameterize("Donald E. Knuth", "-"), "donald-e-knuth");
    assert_eq!(parameterize("Café Münster", "_"), "cafe_munster");
    assert_eq!(parameterize("foo bar", ""), "foobar");
    assert_eq!(parameterize("Hello, World!", "-"), "hello-world");
    assert_eq!(parameterize("  spaces  around  ", "-"), "spaces-around");
    assert_eq!(parameterize("multiple---dashes", "-"), "multiple-dashes");
    assert_eq!(parameterize("under_score", "-"), "under-score");
    assert_eq!(parameterize("Hello World", "_"), "hello_world");
    assert_eq!(parameterize("naïve café", "-"), "naive-cafe");
    assert_eq!(parameterize("Straße", "-"), "strasse");
    assert_eq!(parameterize("foo_bar_baz", "-"), "foo-bar-baz");
    assert_eq!(parameterize("!!!", "-"), "");
    assert_eq!(parameterize("", "-"), "");
    assert_eq!(parameterize("a.b.c", "-"), "a-b-c");
    assert_eq!(parameterize("100% pure", "-"), "100-pure");
    assert_eq!(parameterize("x", ""), "x");
    assert_eq!(parameterize("one two three", "_"), "one_two_three");
    assert_eq!(parameterize("a b", "+"), "a+b");
    assert_eq!(parameterize(" a b ", "+"), "a+b");
    assert_eq!(parameterize("foo  bar", "+"), "foo+bar");
    assert_eq!(parameterize("UPPER CASE", "-"), "upper-case");
    assert_eq!(parameterize("  foo  ", "::"), "foo");
    assert_eq!(parameterize(" a ", "a"), "");
}

#[test]
fn optimized_suffix_and_casing_edge_cases() {
    assert_eq!(pluralize("matrex"), "matrices");
    assert_eq!(pluralize("vertix"), "vertices");
    assert_eq!(pluralize("indix"), "indices");
    assert_eq!(singularize("crises"), "crisis");
    assert_eq!(camelize("a  b", true), "A_b");
    assert_eq!(camelize("trailing ", true), "Trailing_");
    assert_eq!(camelize("École_Normale", false), "écoleNormale");
    assert_eq!(underscore("Foo::Bar-Baz"), "foo/bar_baz");
    assert_eq!(underscore("ΟΣ"), "ος");
    assert_eq!(humanize("ΟΣ"), "Ος");
    assert_eq!(humanize("foo__bar"), "Foo  bar");
    assert_eq!(underscore(""), "");
}

#[test]
fn parameterize_treats_the_separator_as_literal_edge_text() {
    // Separators are stripped from both ends as literal text, including when
    // they contain ASCII letters or multiple bytes. This matches the upstream
    // regex trimming behaviour and is pinned here to prevent regressions.
    assert_eq!(parameterize("xray", "x"), "ray");
    assert_eq!(parameterize("x", "x"), "");
    assert_eq!(parameterize(" a ", "aa"), "a");
    assert_eq!(parameterize(" a ", "é"), "a");
    assert_eq!(parameterize("ä ö", "é"), "aéo");
    assert_eq!(parameterize("---", "x"), "");
    assert_eq!(parameterize("foo bar", ""), "foobar");
}
