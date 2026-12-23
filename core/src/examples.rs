//! A hundred real and proposed works, each read as a recipe of moves. They
//! are studies of an idea, and not models of the works themselves: the seed
//! varies them, and any two can be crossed.

use crate::arcology;
use crate::bridge;
use crate::dwell;
use crate::estate;
use crate::grammar::Grammar;
use crate::keep;
use crate::math::Rng;
use crate::moves;
use crate::space;

/// Word, name, place, type, the two sizes and the moves.
pub type Example = (&'static str, &'static str, &'static str, &'static str, i32, i32, &'static str);

pub const EXAMPLES: [Example; 115] = [
    // Towers.
    ("shanghai-tower", "Shanghai Tower", "Shanghai", "tower", 128, 62, "triangle,taper,twist,cleft,single,glass,slant"),
    ("turning-torso", "Turning Torso", "Malmo", "tower", 54, 34, "square,drums,twist,whole,single,cells,pergola"),
    ("absolute-world", "Absolute World", "Mississauga", "tower", 56, 40, "ellipse,prism,twist,whole,single,balconies,pergola"),
    ("cayan", "Cayan Tower", "Dubai", "tower", 73, 38, "square,prism,turn,whole,single,deep,pergola"),
    ("evolution", "Evolution Tower", "Moscow", "tower", 55, 40, "square,prism,twist,whole,single,glass,helix"),
    ("gherkin", "30 St Mary Axe", "London", "tower", 41, 50, "circle,gherkin,upright,spiral-gardens,single,diagrid,dome"),
    ("burj-khalifa", "Burj Khalifa", "Dubai", "tower", 128, 70, "wye,setbacks,upright,whole,single,fins,mast"),
    ("taipei", "Taipei 101", "Taipei", "tower", 101, 54, "square,pagoda,upright,whole,single,glass,mast"),
    ("petronas", "Petronas Towers", "Kuala Lumpur", "tower", 88, 60, "octagon,setbacks,upright,whole,skybridge,shelves,tips"),
    ("shard", "The Shard", "London", "tower", 87, 60, "octagon,needle,upright,whole,single,glass,lantern"),
    ("aqua", "Aqua Tower", "Chicago", "tower", 82, 44, "bar,prism,upright,whole,single,wave-balconies,garden"),
    ("bosco", "Bosco Verticale", "Milan", "tower", 27, 38, "square,prism,upright,whole,family,planted,garden,granite"),
    ("marina-city", "Marina City", "Chicago", "tower", 61, 40, "petals,prism,upright,raised,family,balconies,pergola,concrete"),
    ("hearst", "Hearst Tower", "New York", "tower", 46, 48, "square,prism,upright,erosion,single,diagrid,pergola,steel"),
    ("agbar", "Torre Glories", "Barcelona", "tower", 38, 40, "circle,gherkin,upright,whole,single,drift,dome"),
    ("al-bahar", "Al Bahar Towers", "Abu Dhabi", "tower", 29, 44, "circle,gherkin,upright,whole,family,honeycomb,slant,bronze"),
    ("canton", "Canton Tower", "Guangzhou", "tower", 110, 44, "ellipse,hourglass,ease,whole,single,braces,mast"),
    ("lotte", "Lotte World Tower", "Seoul", "tower", 123, 66, "squircle,needle,upright,cleft,single,fins,lantern"),
    ("steinway", "111 West 57th Street", "New York", "tower", 84, 30, "square,needle,upright,terraces,single,fins,lantern,clay tile"),
    ("vessel-tower", "56 Leonard Street", "New York", "tower", 57, 38, "square,prism,shift,pixels,single,balconies,pergola"),
    ("mahanakhon", "King Power Mahanakhon", "Bangkok", "tower", 77, 42, "square,prism,upright,pixels,single,glass,pergola"),
    ("leeza", "Leeza SOHO", "Beijing", "tower", 45, 54, "ellipse,prism,turn,canyon,single,shelves,slant"),
    ("one-thousand", "One Thousand Museum", "Miami", "tower", 62, 40, "bar,shoulders,upright,whole,single,cells,garden,whitewash"),
    ("omniturm", "Omniturm", "Frankfurt", "tower", 45, 40, "square,prism,sway,whole,single,glass,pergola"),
    ("telus", "Vancouver House", "Vancouver", "tower", 49, 40, "triangle,flare,ease,whole,single,chequer,garden"),
    ("nakagin", "Nakagin Capsule Tower", "Tokyo", "arcology", 60, 150, "linked,windows,closed,capsules,square-foot,bare,pale"),
    ("bahrain-wtc", "Bahrain World Trade Center", "Manama", "tower", 50, 60, "leaf,needle,upright,whole,ladder,shelves,mast"),
    ("grove", "Grove at Grand Bay", "Miami", "tower", 20, 40, "square,prism,turn,whole,family,balconies,garden"),
    ("jinling", "Raffles City Chongqing", "Chongqing", "tower", 70, 60, "ellipse,prism,bow,whole,skydeck,shelves,garden"),
    ("wangjing", "Wangjing SOHO", "Beijing", "tower", 42, 60, "ellipse,gherkin,upright,whole,family,wave-shelves,dome"),
    // Houses and smaller works.
    ("fallingwater", "Fallingwater", "Pennsylvania", "house", 3, 17, "free,straight,eaves,ribbon,bare,wall-stone,with-plaster,plain"),
    ("farnsworth", "Farnsworth House", "Illinois", "house", 1, 20, "block,straight,flat,whole-glass,bare,trim-white,plain"),
    ("savoye", "Villa Savoye", "Poissy", "house", 2, 18, "block,straight,flat,ribbon,bare,wall-white,with-white,plain"),
    ("eames", "Eames House", "California", "house", 2, 16, "block,straight,flat,workshop,bare,trim-steel,plain"),
    ("barragan", "Casa Barragan", "Mexico City", "house", 2, 14, "free,flat,squares,bare,wall-plaster,with-earth,plain"),
    ("aalto", "Villa Mairea", "Noormarkku", "house", 2, 20, "ell,eaves,pairs,upright-fins,wall-white,with-larch"),
    ("kaufmann", "Kaufmann Desert House", "Palm Springs", "house", 1, 22, "free,eaves,panorama,louvres,with-stone,wall-white"),
    ("chemosphere", "Elrod House", "Palm Springs", "house", 1, 20, "curved,shell,panorama,bare,wall-concrete"),
    ("vals", "Therme Vals idea", "Vals", "house", 1, 22, "block,flat,turf,slots,bare,wall-stone,with-stone,plain"),
    ("sea-ranch", "Sea Ranch", "California", "house", 2, 14, "free,shed,squares,bare,wall-larch,with-larch"),
    ("vanna", "Vanna Venturi House", "Philadelphia", "house", 2, 15, "block,gable,squares,band,wall-plaster"),
    ("butterfly-house", "Alexander butterfly house", "Palm Springs", "house", 1, 17, "block,butterfly,panorama,bare,wall-white,with-stone"),
    ("kimbell", "Kimbell Art Museum idea", "Fort Worth", "house", 1, 23, "block,vaults,slots,wall-concrete,with-limestone,plain"),
    ("black-house", "Black timber cabin", "Norway", "house", 2, 11, "block,gable,black-metal,panorama,bare,wall-charred,with-charred,plain"),
    ("glass-house", "Glass House", "Connecticut", "house", 1, 18, "block,flat,whole-glass,bare,trim-black,with-brick,plain"),
    // Bridges.
    ("golden-gate", "Golden Gate Bridge", "San Francisco", "bridge", 67, 1280, "straight-line,suspension,mast-h,road-deck,rails,red-steel"),
    ("brooklyn", "Brooklyn Bridge", "New York", "bridge", 41, 486, "straight-line,suspension,mast-h,road-deck,rails,stone"),
    ("millau", "Millau Viaduct", "Aveyron", "bridge", 120, 342, "arc-line,fan-stays,mast-a,road-deck,rails,white-steel"),
    ("helix-bridge", "Helix Bridge", "Singapore", "bridge", 9, 65, "arc-line,helix,foot-deck,glass-edge,steel"),
    ("henderson", "Henderson Waves", "Singapore", "bridge", 36, 57, "waves,wings,foot-deck,wood"),
    ("mujer", "Puente de la Mujer", "Buenos Aires", "bridge", 7, 102, "straight-line,harp-stays,mast-lean,foot-deck,white-steel"),
    ("alamillo", "Alamillo Bridge", "Seville", "bridge", 14, 200, "straight-line,harp-stays,mast-lean,road-deck,white-steel"),
    ("sydney-harbour", "Sydney Harbour Bridge", "Sydney", "bridge", 49, 503, "straight-line,through-arch,road-deck,rails,steel"),
    ("gateshead", "Gateshead Millennium Bridge", "Gateshead", "bridge", 6, 105, "arc-line,leaf-arch,foot-deck,white-steel"),
    ("octavio", "Octavio Frias de Oliveira Bridge", "Sao Paulo", "bridge", 20, 290, "crossing,fan-stays,mast-cross,road-deck,concrete"),
    ("root-bridges", "Living root bridges", "Meghalaya", "bridge-foot", 8, 30, "hump,roots,foot-deck,wood"),
    ("pont-du-gard", "Pont du Gard", "Nimes", "bridge", 48, 180, "straight-line,viaduct,foot-deck,stone"),
    ("ponte-vecchio", "Ponte Vecchio", "Florence", "bridge-city", 9, 90, "straight-line,house-deck,deck-arch,stone"),
    ("rialto", "Covered market bridges", "Venice and elsewhere", "bridge-city", 8, 60, "hump,market-deck,deck-arch,stone"),
    ("langkawi", "Langkawi Sky Bridge", "Langkawi", "bridge", 100, 125, "arc-line,fan-stays,mast-needle,foot-deck,steel"),
    ("zubizuri", "Zubizuri", "Bilbao", "bridge", 9, 75, "arc-line,leaf-arch,foot-deck,glass-edge,white-steel"),
    ("lucky-knot", "Lucky Knot", "Changsha", "bridge", 24, 100, "waves,web,foot-deck,red-steel"),
    ("garden-bridge", "Garden Bridge proposal", "London", "bridge-foot", 14, 180, "ess-line,garden-deck,beam,planted-edge,bronze"),
    ("infinite-bridge", "The Infinite Bridge", "Aarhus", "bridge", 5, 60, "ring-line,beam,foot-deck,wood"),
    ("forth", "Forth Bridge", "Edinburgh", "bridge", 46, 420, "straight-line,truss,rail-deck,red-steel"),
    ("humen", "Bixby Creek Bridge", "California", "bridge", 79, 110, "straight-line,deck-arch,road-deck,concrete"),
    ("sunniberg", "Lupu Bridge", "Shanghai", "bridge", 46, 550, "straight-line,basket,road-deck,white-steel"),
    ("nanpu", "Nanpu Bridge", "Shanghai", "bridge", 46, 423, "spiral-line,fan-stays,mast-h,road-deck,concrete"),
    // Joined buildings, giants and proposals.
    ("cctv", "CCTV Headquarters", "Beijing", "arcology", 234, 220, "loop,lattice,closed,alone,square-foot,bare,silver"),
    ("linked-hybrid", "Linked Hybrid", "Beijing", "sky-city", 100, 260, "linked,windows,closed,alone,lagoon,roof-farm,silver"),
    ("marina-bay", "Marina Bay Sands", "Singapore", "tower", 57, 70, "bar,bell,bow,whole,skydeck,shelves,garden"),
    ("interlace", "The Interlace", "Singapore", "tower", 24, 70, "bar,prism,fan,gardens,kiss,planted,garden"),
    ("guangzhou-circle", "Guangzhou Circle", "Guangzhou", "arcology", 200, 180, "hoop,floors,closed,alone,lagoon,bare,copper"),
    ("grande-arche", "Gateway arches", "Suzhou and elsewhere", "arcology", 300, 200, "gate,curtain,closed,alone,square-foot,bare,silver"),
    ("palace-of-soviets", "Biosphere", "Montreal", "arcology", 200, 220, "orb,hex,closed,alone,lagoon,bare,silver"),
    ("sphere-vegas", "Great spheres", "Las Vegas and elsewhere", "arcology", 200, 260, "orb,louvres,closed,alone,square-foot,bare,dark"),
    ("shukhov", "Shukhov Tower", "Moscow", "arcology", 260, 150, "waisted,lattice,closed,alone,square-foot,spire,silver"),
    ("samarra", "Great Mosque minaret", "Samarra", "arcology", 200, 180, "ziggurat,windows,closed,alone,square-foot,bare,sand"),
    ("shimizu", "Shimizu Mega-City Pyramid", "Tokyo Bay, proposed", "arcology", 1200, 1200, "truss-pyramid,curtain,closed,alone,sea,bare,silver"),
    ("x-seed", "X-Seed 4000", "Tokyo Bay, proposed", "arcology", 1500, 1200, "mountain,giant,portholes,orbit,sea,spire,silver"),
    ("the-line", "The Line", "Neom, proposed", "arcology", 500, 700, "wall-city,curtain,slot,alone,mounds,roof-farm,silver"),
    ("walking-city", "Walking City", "Archigram, 1964", "arcology", 260, 420, "walker,windows,closed,capsules,square-foot,beacons,silver"),
    ("plug-in-city", "Plug-In City", "Archigram, 1964", "arcology", 260, 320, "linked,tiles,closed,capsules,square-foot,beacons,clay"),
    ("cloud-nine", "Cloud Nine", "Buckminster Fuller", "arcology", 900, 800, "cloud,lattice,closed,alone,mounds,bare,silver"),
    ("lilypad", "Floating eco-cities", "Proposed", "arcology", 260, 700, "hills,terraced,groove,piers,sea,turbines,pale"),
    ("hyperion", "Vertical farm towers", "Proposed", "sky-city", 420, 360, "linked,hex,closed,alone,mounds,turbines,cedar"),
    ("dragonfly", "Tree towers", "Proposed", "arcology", 600, 460, "tree,cellular,closed,alone,mounds,petal-crown,pale"),
    ("downtown-circle", "Downtown Circle", "Dubai, proposed", "sky-city", 550, 900, "ring-deck,hex,closed,alone,square-foot,bare,pale"),
    ("nautilus-house", "Nautilus House", "Naucalpan", "arcology", 200, 300, "nautilus,cellular,closed,alone,mounds,bare,sand"),
    ("moses", "Tower of Babel", "after Bruegel, 1563", "arcology", 420, 420, "ziggurat,ribbed,bites,alone,mounds,bare,sand"),
    ("sky-mile", "Sky Mile Tower", "Tokyo Bay, proposed", "arcology", 1500, 420, "waisted,giant,breaks,orbit,sea,spire,silver"),
    // Space.
    ("stanford-torus", "Stanford torus", "NASA and Stanford, 1975", "space-station", 0, 1790, "torus,ball-hub,six-arms,mirror-power,port,plates,townland,ceramic-hull"),
    ("oneill", "O'Neill cylinder", "Gerard K. O'Neill, 1976", "space-station", 0, 2000, "cylinder,plates,lakes,port,white-hull"),
    ("bernal", "Bernal sphere", "1929 and 1970s", "space-station", 0, 1000, "sphere,plates,townland,sail-power,port,white-hull"),
    ("space-wheel", "Von Braun wheel", "1952", "space-station", 0, 300, "wheel,drum-hub,three-arms,rows-power,windows-hull,white-hull"),
    ("iss", "Space station of modules", "Low orbit, since 1998", "space-station", 0, 220, "modules,plates,fleet,white-hull"),
    ("obayashi", "Space elevator", "Obayashi, proposed for 2050", "space-elevator", 400, 400, "waisted,lattice,closed,piers,sea,tether,pale"),
    ("bishop", "Bishop ring", "Forrest Bishop, 1997", "space-station", 0, 2000, "open-ring,needle-hub,wire-arms,lakes,plates,ceramic-hull"),
    ("mars-science", "Domed Mars city", "Proposed", "space-colony", 0, 420, "domes,lattice-hull,forest,white-hull"),
    ("moon-village", "Moon village", "Proposed", "space-colony", 0, 320, "domes,plates,townland,ceramic-hull"),
    ("neuschwanstein", "Neuschwanstein Castle", "Schwangau", "keep", 5, 130, "ridge-castle,snow-peaks,gabled-palas,round-towers,cone-roofs,twin-gate,white-render,romanesque,bare-ward"),
    ("chambord", "Chateau de Chambord", "Loir-et-Cher", "keep", 3, 160, "grand-chateau,wet-moat,chateau-block,round-towers,cone-roofs,tower-gate,white-render,renaissance,court-gardens"),
    ("himeji", "Himeji Castle", "Himeji", "keep", 5, 130, "stone-bases,stepped-hill,tenshu,square-towers,swept-tiles,timber-gate,white-plaster,sengoku,ward-orchard"),
    ("carcassonne", "Cite de Carcassonne", "Carcassonne", "keep", 4, 200, "walled-town,level-park,great-keep,round-towers,cone-roofs,twin-gate,grey-ashlar,gothic,ward-village"),
    ("alhambra", "Alhambra", "Granada", "keep", 3, 120, "court-palace,rock-crag,great-keep,square-towers,crenels,iwan-gate,ochre-earth,moorish,water-channels"),
    ("taj-mahal", "Taj Mahal", "Agra", "keep", 3, 170, "garden-tomb,level-park,iwan-tomb,minarets,chhatris,iwan-gate,white-marble,mughal,water-channels"),
    ("eilean-donan", "Eilean Donan Castle", "Dornie", "keep", 4, 70, "hill-ward,lake-isle,great-keep,square-towers,crenels,tower-gate,grey-ashlar,romanesque,bare-ward"),
    ("bodiam", "Bodiam Castle", "East Sussex", "keep", 2, 60, "four-square,wet-moat,open-ward,round-towers,machicolated,drawbridge,honey-ashlar,gothic,bare-ward"),
    ("krak", "Krak des Chevaliers", "Homs", "keep", 4, 140, "concentric,rock-crag,drum-keep,round-towers,crenels,tower-gate,honey-ashlar,romanesque,bare-ward"),
    ("mont-saint-michel", "Mont Saint-Michel", "Normandy", "keep", 5, 190, "mount-abbey,lake-isle,minster,round-towers,crenels,tower-gate,dark-granite,gothic,ward-village"),
    ("hagia-sophia", "Hagia Sophia", "Istanbul", "keep", 3, 130, "domed-precinct,level-park,half-domes,minarets,cone-roofs,tower-gate,ochre-earth,byzantine,ward-orchard"),
    ("potala", "Potala Palace", "Lhasa", "keep", 7, 230, "hill-palace,rock-crag,white-palace,square-towers,balustraded,timber-gate,white-oxblood,tibetan,bare-ward"),
    ("saint-basil", "Saint Basil's Cathedral", "Moscow", "keep", 5, 80, "chapel-cluster,level-park,tent-spire,belfries,steeples,tower-gate,many-colours,byzantine,bare-ward"),
    ("chenonceau", "Chateau de Chenonceau", "Loire Valley", "keep", 3, 100, "river-gallery,river-bank,chateau-block,round-towers,cone-roofs,tower-gate,white-render,renaissance,court-gardens"),
    ("bran", "Bran Castle", "Bran", "keep", 4, 60, "hill-ward,rock-crag,gabled-palas,round-towers,cone-roofs,tower-gate,white-claytile,romanesque,bare-ward"),
];

pub const GRAMMARS: [&Grammar; 5] = [&bridge::GRAMMAR, &arcology::GRAMMAR, &space::GRAMMAR, &estate::GRAMMAR, &keep::GRAMMAR];

/// The family of a word in the grammar of a type. Families of different
/// grammars get different numbers.
fn family(word: &str) -> Option<usize> {
    for (i, g) in GRAMMARS.iter().enumerate() {
        if let Some((f, _)) = g.find(word) {
            return Some(100 * (i + 1) + f);
        }
    }
    None
}

fn family_in(kind: &str, word: &str) -> Option<usize> {
    if kind.starts_with("tower") {
        for f in 0..moves::FAMILIES.len() {
            for i in 0..moves::FAMILIES[f].1 {
                if moves::MOVES[moves::first(f) + i].id == word {
                    return Some(f);
                }
            }
        }
        return Some(50);
    }
    if let Some(f) = family(word) {
        return Some(f);
    }
    for f in 0..dwell::FAMILIES.len() {
        for i in 0..dwell::FAMILIES[f].1 {
            if dwell::MOVES[dwell::first(f) + i].0 == word {
                return Some(f);
            }
        }
    }
    None
}

pub fn find(id: &str) -> Option<&'static Example> {
    for e in EXAMPLES.iter() {
        if e.0 == id {
            return Some(e);
        }
    }
    None
}

/// Replaces `like:ID` by the moves of that example. Where several examples
/// speak of the same family, the seed decides which of them is heard. Words
/// that were asked for by themselves come last, and so win.
pub fn expand(kind: &str, text: &str, seed: u64) -> String {
    let mut said: Vec<(usize, Vec<&'static str>)> = Vec::new();
    let mut own = String::new();
    for word in text.split(',') {
        let word = word.trim();
        if word.starts_with("like:") {
            if let Some(e) = find(&word[5..]) {
                for w in e.6.split(',') {
                    let f = match family_in(kind, w) {
                        Some(f) => f,
                        None => continue,
                    };
                    let mut at = said.len();
                    for i in 0..said.len() {
                        if said[i].0 == f {
                            at = i;
                        }
                    }
                    if at == said.len() {
                        said.push((f, Vec::new()));
                    }
                    said[at].1.push(w);
                }
            }
        } else if !word.is_empty() {
            own.push(',');
            own.push_str(word);
        }
    }
    let mut rng = Rng::new(seed ^ 0x5EED);
    let mut out = String::new();
    for (_, list) in said.iter() {
        out.push_str(list[rng.below(list.len())]);
        out.push(',');
    }
    out.push_str(own.trim_start_matches(','));
    out
}
