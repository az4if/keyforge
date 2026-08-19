//! Word lists for passphrase and username generation.
//!
//! These are plain, everyday English words with no punctuation or
//! capitalization baked in — casing is applied at generation time.
//! Swap any of these arrays out for your own vocabulary (a larger
//! diceware-style list, a different language, brand-specific words,
//! etc.) without touching the generation logic in `lib.rs`.

/// General-purpose pool used for multi-word passphrases. Mixes nouns,
/// adjectives, and verbs so passphrases don't all read the same way.
pub const WORDS: &[&str] = &[
    "amber", "anchor", "antler", "apex", "arbor", "arrow", "ash", "aspen",
    "badge", "banjo", "barn", "basin", "beacon", "birch", "bison", "blanket",
    "bloom", "bolt", "bramble", "brass", "brave", "breeze", "bridge", "brisk",
    "brook", "bugle", "cabin", "candle", "canyon", "cargo", "cedar", "chalk",
    "channel", "charcoal", "chestnut", "cinder", "clover", "coast", "cobalt",
    "comet", "compass", "copper", "coral", "cove", "crag", "crane", "crescent",
    "cricket", "crimson", "crumb", "crystal", "current", "dawn", "delta",
    "denim", "desert", "dune", "dusk", "eagle", "ember", "engine", "ferry",
    "fiddle", "flannel", "flint", "forge", "fossil", "fountain", "fox",
    "garnish", "garnet", "gather", "geyser", "glacier", "glimmer", "gorge",
    "granite", "gravel", "grove", "gully", "hallway", "harbor", "harvest",
    "hatch", "hawk", "hazel", "heron", "hollow", "husk", "imminent", "indigo",
    "inlet", "ivory", "jade", "jasmine", "jetty", "junction", "kestrel",
    "kettle", "kindle", "lagoon", "lantern", "larch", "ledger", "lichen",
    "linen", "loft", "lumber", "lynx", "magnet", "maple", "marble", "marrow",
    "meadow", "mesa", "mint", "mirror", "mist", "mitten", "moss", "mustard",
    "nectar", "nest", "nickel", "nimble", "nudge", "oasis", "oatmeal",
    "obsidian", "ochre", "olive", "onyx", "orbit", "otter", "outpost",
    "paddle", "paisley", "parcel", "parsley", "pebble", "pelican", "pepper",
    "pewter", "pigment", "pine", "pioneer", "pivot", "plank", "plateau",
    "plum", "pocket", "prairie", "prism", "quarry", "quartz", "quiet",
    "quill", "quiver", "rafter", "ravine", "reed", "relic", "ridge", "rift",
    "ripple", "river", "rivet", "rocket", "rooster", "rustic", "saddle",
    "saffron", "sandbar", "satchel", "sequoia", "shale", "shallow", "shelter",
    "shingle", "shore", "shovel", "sienna", "silo", "sketch", "slate",
    "sliver", "sparrow", "spindle", "spruce", "steady", "stitch", "stone",
    "stork", "stream", "sturdy", "summit", "sundial", "surplus", "swallow",
    "tangle", "tattle", "teapot", "tender", "terrace", "thicket", "thistle",
    "thorn", "thread", "thunder", "timber", "tinder", "toast", "torch",
    "trellis", "trestle", "trout", "tumble", "tundra", "tunnel", "turnip",
    "twig", "umber", "valley", "vapor", "veranda", "violet", "walnut",
    "warble", "warden", "wattle", "whimsy", "whistle", "whomever", "wicker",
    "willow", "windmill", "wisteria", "wobble", "woodland", "wren", "yonder",
    "zephyr",
];

/// Adjectives used for adjective+noun style usernames.
pub const ADJECTIVES: &[&str] = &[
    "amber", "ancient", "arctic", "atomic", "autumn", "blazing", "bold",
    "botanical", "brisk", "bronze", "brave", "calm", "clever", "cobalt",
    "coastal", "coral", "cosmic", "crimson", "crisp", "cryptic", "curious",
    "dapper", "dazzling", "distant", "dusty", "eager", "electric", "elegant",
    "faint", "feral", "fleet", "fluent", "fond", "frosty", "gentle", "gilded",
    "golden", "granite", "gravel", "hazy", "hidden", "hollow", "humble",
    "icy", "indigo", "jagged", "jovial", "keen", "kindred", "lively", "lofty",
    "lucid", "lunar", "lush", "marble", "mellow", "merry", "mighty", "misty",
    "mossy", "muted", "nimble", "noble", "northern", "nutty", "obsidian",
    "opal", "orbital", "pale", "pastel", "placid", "polar", "polished",
    "prime", "prompt", "quiet", "radiant", "rapid", "rare", "restless",
    "rugged", "rustic", "sandy", "scarlet", "serene", "sharp", "silent",
    "silver", "sleek", "solar", "solid", "sparse", "spry", "steady",
    "stellar", "stoic", "subtle", "sunny", "swift", "tidy", "tranquil",
    "twilight", "vast", "velvet", "vernal", "vivid", "wandering", "warm",
    "wild", "winter", "wooden", "zesty",
];

/// Nouns used for adjective+noun style usernames.
pub const NOUNS: &[&str] = &[
    "anchor", "antelope", "arbor", "badger", "banjo", "basin", "beacon",
    "birch", "bison", "boulder", "bramble", "bugle", "canyon", "cascade",
    "cedar", "chestnut", "cinder", "clover", "comet", "compass", "condor",
    "coral", "cottage", "coyote", "crane", "cricket", "crow", "current",
    "dolphin", "eagle", "ember", "falcon", "fern", "ferry", "finch", "fox",
    "gazelle", "glacier", "gorge", "grove", "harbor", "hawk", "heron",
    "hollow", "hornet", "ibis", "jackal", "jasper", "kestrel", "kite",
    "lagoon", "lantern", "lark", "lemur", "lighthouse", "linden", "lynx",
    "magnet", "magpie", "mallard", "maple", "marlin", "meadow", "mesa",
    "mirror", "moss", "mustang", "nettle", "nova", "oasis", "oak", "orca",
    "osprey", "otter", "owl", "panther", "pebble", "pelican", "phoenix",
    "pigeon", "pine", "prairie", "puffin", "quail", "quarry", "rabbit",
    "raven", "reed", "ridge", "river", "rocket", "rooster", "sable",
    "salamander", "sequoia", "shark", "sparrow", "sphinx", "spruce",
    "starling", "stork", "summit", "swallow", "tanager", "thistle", "thrush",
    "thunder", "tiger", "timber", "toucan", "trout", "tundra", "turtle",
    "viper", "walnut", "warbler", "willow", "wolf", "wren", "yak", "zebra",
];
