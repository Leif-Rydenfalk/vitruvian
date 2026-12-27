//! A hundred real and proposed works, each read as a recipe of moves. They
//! are studies of an idea, and not models of the works themselves: the seed
//! varies them, and any two can be crossed.

use crate::arcology;
use crate::landmark;
use crate::bridge;
use crate::burg;
use crate::chamber;
use crate::dwell;
use crate::estate;
use crate::crag;
use crate::dread;
use crate::newcast;
use crate::fuse;
use crate::grammar::Grammar;
use crate::hall;
use crate::keep;
use crate::math::Rng;
use crate::moves;
use crate::quarter;
use crate::space;

/// Word, name, place, type, the two sizes and the moves.
pub type Example = (&'static str, &'static str, &'static str, &'static str, i32, i32, &'static str);

pub const EXAMPLES: &[Example] = &[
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
    ("bahrain-wtc", "Bahrain World Trade Center", "Manama", "tower", 50, 60, "leaf,needle,upright,whole,ladder,shelves,mast"),
    ("grove", "Grove at Grand Bay", "Miami", "tower", 20, 40, "square,prism,turn,whole,family,balconies,garden"),
    ("jinling", "Raffles City Chongqing", "Chongqing", "tower", 70, 60, "ellipse,prism,bow,whole,skydeck,shelves,garden"),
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
    ("marina-bay", "Marina Bay Sands", "Singapore", "tower", 57, 70, "bar,bell,bow,whole,skydeck,shelves,garden"),
    ("grande-arche", "Gateway arches", "Suzhou and elsewhere", "arcology", 300, 200, "gate,curtain,closed,alone,square-foot,bare,silver"),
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
    // Interiors.
    ("room-changi", "Rain vortex garden", "Jewel Changi, Singapore", "interior", 5, 64, "round-room,vortex,living-wall,green-rims,flagstones,daylight,garden-use,waterfall"),
    ("room-binhai", "Tianjin Binhai Library", "Tianjin", "interior", 7, 44, "eye,plain-ceiling,white-wall,white-rims,marble-floor,cove-lights,bare-use,orb-room"),
    ("room-guggenheim", "Guggenheim rotunda", "New York", "interior", 6, 32, "rotunda,glass-net,white-wall,white-rims,marble-floor,daylight,bare-use,clear-centre"),
    ("room-aliyev", "Heydar Aliyev Center", "Baku", "interior", 3, 36, "flowing,lobes,white-wall,white-rims,marble-floor,light-lines,bare-use,grove-trees"),
    ("room-daxing", "Beijing Daxing Airport", "Beijing", "interior", 4, 72, "nave,funnels,window-wall,white-rims,marble-floor,daylight,terminal-use,clear-centre"),
    ("room-barajas", "Barajas Terminal 4", "Madrid", "interior", 3, 50, "nave,bamboo-waves,window-wall,white-rims,stone-floor,daylight,terminal-use,clear-centre"),
    ("room-exeter", "Phillips Exeter Library", "Exeter, New Hampshire", "interior", 4, 18, "atrium,waffle,circle-wall,oak-rims,oak-floor,daylight,bare-use,clear-centre"),
    ("room-stuttgart", "Stuttgart City Library", "Stuttgart", "interior", 5, 36, "atrium,glass-grid,shelf-wall,white-rims,marble-floor,daylight,bare-use,clear-centre"),
    ("room-hyatt", "Hyatt Regency atrium", "San Francisco", "interior", 14, 52, "leaning-floors,glass-grid,cast-wall,white-rims,flagstones,daylight,lobby-use,wire-sphere"),
    ("room-solna", "Solna centrum station", "Stockholm", "interior", 1, 20, "grotto,rock-roof,red-rock,white-rims,dark-floor,daylight,metro-use,clear-centre"),
    ("room-seattle", "Seattle Central Library", "Seattle", "interior", 5, 40, "nave,glass-net,lattice-wall,glass-rims,smooth-concrete,daylight,library-use,clear-centre"),
    ("room-johnson-wax", "Johnson Wax workroom", "Racine, Wisconsin", "interior", 3, 38, "column-forest,lilies,tall-brick,white-rims,carpet,daylight,office-use,clear-centre"),
    ("room-barcelona", "Barcelona Pavilion", "Barcelona", "interior", 1, 14, "salon,plain-ceiling,white-wall,white-rims,stone-floor,daylight,bare-use,onyx-wall"),
    ("room-beinecke", "Beinecke Library", "New Haven", "interior", 4, 30, "nave,waffle,alabaster,glass-rims,marble-floor,daylight,bare-use,book-tower"),
    ("room-brasilia", "Cathedral of Brasilia", "Brasilia", "interior", 3, 52, "round-room,crown-ribs,coloured-glass,white-rims,marble-floor,daylight,chapel-use,clear-centre"),
    ("room-grundtvig", "Grundtvig's Church", "Copenhagen", "interior", 5, 26, "aisles,pointed,tall-brick,white-rims,stone-floor,daylight,chapel-use,clear-centre"),
    ("room-jubilee", "Jubilee Church", "Rome", "interior", 4, 20, "nave,glass-grid,window-wall,white-rims,stone-floor,daylight,chapel-use,sail-walls"),
    ("room-alexandrina", "Bibliotheca Alexandrina", "Alexandria", "interior", 6, 64, "column-forest,eyelids,slat-wall,white-rims,oak-floor,daylight,library-use,clear-centre"),
    ("room-oodi", "Oodi library stair", "Helsinki", "interior", 3, 20, "round-room,plain-ceiling,cast-wall,light-rims,smooth-concrete,cove-lights,bare-use,helix-stair"),
    ("room-rock-church", "Temppeliaukio Church", "Helsinki", "interior", 2, 26, "round-room,copper-disc,rough-rock,white-rims,smooth-concrete,daylight,chapel-use,clear-centre"),
    ("room-kimbell", "Kimbell Art Museum", "Fort Worth", "interior", 1, 21, "nave,cycloids,ashlar,white-rims,oak-floor,daylight,museum-use,clear-centre"),
    ("room-reichstag", "Reichstag dome", "Berlin", "interior", 3, 38, "round-room,glass-net,window-wall,glass-rims,smooth-concrete,daylight,bare-use,mirror-cone"),
    ("room-liege", "Liege-Guillemins station", "Liege", "interior", 2, 60, "nave,spine-light,window-wall,white-rims,stone-floor,daylight,metro-use,clear-centre"),
    ("room-tama", "Tama Art University Library", "Tokyo", "interior", 2, 30, "arcades,plain-ceiling,arch-wall,white-rims,smooth-concrete,daylight,bare-use,clear-centre"),
    ("room-crossrail", "Crossrail Place roof garden", "London", "interior", 1, 28, "nave,glulam,window-wall,glass-rims,flagstones,daylight,garden-use,clear-centre"),
    ("room-mercedes", "Mercedes-Benz Museum", "Stuttgart", "interior", 4, 46, "rotunda,plain-ceiling,cast-wall,white-rims,smooth-concrete,track-lights,cars-use,clear-centre"),
    ("room-vennesla", "Vennesla Library", "Vennesla, Norway", "interior", 1, 22, "nave,portals,white-wall,oak-rims,smooth-concrete,daylight,library-use,clear-centre"),
    ("room-falling-room", "Fallingwater living room", "Mill Run, Pennsylvania", "interior", 1, 11, "salon,plain-ceiling,rough-rock,oak-rims,flagstones,cove-lights,home-use,clear-centre"),
    ("room-brick-loft", "Warehouse loft", "North America", "interior", 2, 9, "salon,joists,loft-brick,bronze-rims,oak-floor,track-lights,home-use,clear-centre"),
    ("room-white-loft", "White loft", "North America", "interior", 1, 9, "salon,joists,white-wall,white-rims,oak-floor,daylight,home-use,clear-centre"),
    ("room-leeza-atrium", "Leeza SOHO atrium", "Beijing", "interior", 14, 46, "canyon-hall,glass-net,window-wall,light-rims,dark-floor,daylight,lobby-use,clear-centre"),
    ("room-orsay", "Orsay nave", "Paris", "interior", 4, 36, "nave,glulam,arch-wall,white-rims,stone-floor,globes,museum-use,clear-centre"),
    ("room-oculus", "Oculus, World Trade Center", "New York", "interior", 4, 46, "oval-room,spine-light,light-fins,white-rims,marble-floor,daylight,bare-use,clear-centre"),
    ("room-sagrada", "Sagrada Familia nave", "Barcelona", "interior", 7, 40, "aisles,star-vaults,coloured-glass,white-rims,stone-floor,daylight,chapel-use,clear-centre"),
    ("room-church-light", "Church of the Light", "Ibaraki", "interior", 2, 8, "nave,plain-ceiling,cross-wall,white-rims,oak-floor,daylight,chapel-use,clear-centre"),
    ("room-great-court", "Great Court, British Museum", "London", "interior", 4, 56, "nave,glass-net,ashlar,white-rims,stone-floor,daylight,bare-use,inner-drum"),
    ("room-twa", "TWA Flight Center", "New York", "interior", 3, 44, "flowing,lobes,window-wall,white-rims,carpet,daylight,lounge-use,sky-bridges"),
    ("room-eden", "Eden Project biome", "Cornwall", "interior", 2, 70, "round-room,hex-dome,window-wall,green-rims,flagstones,daylight,garden-use,clear-centre"),
    ("room-kings-cross", "King's Cross concourse", "London", "interior", 2, 56, "round-room,vortex,tall-brick,white-rims,stone-floor,daylight,terminal-use,clear-centre"),
    ("room-hallgrim", "Hallgrimskirkja nave", "Reykjavik", "interior", 5, 26, "aisles,pointed,white-wall,white-rims,smooth-concrete,daylight,chapel-use,clear-centre"),
    ("room-arctic", "Arctic Cathedral", "Tromso", "interior", 2, 20, "nave,tents,white-wall,white-rims,smooth-concrete,daylight,chapel-use,clear-centre"),
    ("room-kanazawa", "Kanazawa station dome", "Kanazawa", "interior", 3, 54, "nave,glass-net,lattice-wall,white-rims,stone-floor,daylight,terminal-use,clear-centre"),
    ("room-tokyo-forum", "Tokyo International Forum", "Tokyo", "interior", 9, 32, "oval-room,spine-light,window-wall,glass-rims,stone-floor,daylight,bare-use,sky-bridges"),
    ("room-sendai", "Sendai Mediatheque", "Sendai", "interior", 3, 44, "column-forest,plain-ceiling,window-wall,light-rims,stone-floor,daylight,lobby-use,clear-centre"),
    ("sydney", "Sydney Opera House", "Sydney", "landmark", 62, 170, "sails,chevron-tiles,pearl,no-cuts,grand-steps,harbour,quiet,by-day"),
    ("bilbao", "Guggenheim Museum", "Bilbao", "landmark", 54, 170, "crumple,shingles,titanium,no-cuts,stone-table,riverside,sculpture,by-day"),
    ("aliyev", "Heydar Aliyev Center", "Baku", "landmark", 60, 230, "swoosh,seamless,pearl,no-cuts,flush,great-plaza,quiet,by-day"),
    ("harbin", "Harbin Opera House", "Harbin", "landmark", 56, 230, "dune,seamless,pearl,no-cuts,flush,landscape,quiet,by-day"),
    ("galaxy", "Galaxy SOHO", "Beijing", "landmark", 80, 230, "pebbles,bands,pearl,no-cuts,flush,city-corner,quiet,by-day"),
    ("habitat", "Habitat 67", "Montreal", "landmark", 42, 130, "module-hill,board-marks,fairface,no-cuts,flush,riverside,quiet,by-day"),
    ("lotus-temple", "Lotus Temple", "Delhi", "landmark", 34, 75, "lotus,seamless,white-marble,no-cuts,stone-table,landscape,quiet,by-day"),
    ("birds-nest", "National Stadium", "Beijing", "landmark", 68, 320, "bowl,nest,titanium,no-cuts,flush,great-plaza,quiet,by-day"),
    ("eden", "Eden Project", "Cornwall", "landmark", 50, 230, "biomes,cushions,titanium,no-cuts,flush,landscape,quiet,by-day"),
    ("pompidou", "Centre Pompidou", "Paris", "landmark", 45, 166, "open-works,pipework,pearl,no-cuts,flush,great-plaza,quiet,by-day"),
    ("future", "Museum of the Future", "Dubai", "landmark", 77, 100, "great-eye,script,titanium,no-cuts,grass-bank,city-corner,quiet,by-day"),
    ("niteroi", "Contemporary Art Museum", "Niterói", "landmark", 17, 52, "saucer,seamless,pearl,no-cuts,flush,harbour,quiet,by-day"),
    ("disney", "Walt Disney Concert Hall", "Los Angeles", "landmark", 46, 130, "crumple,seamless,polished,no-cuts,flush,city-corner,quiet,by-day"),
    ("hemisferic", "Hemisfèric", "Valencia", "landmark", 28, 110, "eyelid,seamless,pearl,no-cuts,stone-table,mirror-pool,quiet,by-day"),
    ("rom", "Royal Ontario Museum Crystal", "Toronto", "landmark", 37, 90, "crystal,seamless,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("selfridges", "Selfridges", "Birmingham", "landmark", 30, 100, "soft-block,sequins,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("qatar", "National Museum of Qatar", "Doha", "landmark", 40, 240, "rose-discs,seamless,sandstone,no-cuts,flush,desert-edge,quiet,by-day"),
    ("brasilia", "Cathedral of Brasília", "Brasília", "landmark", 40, 66, "rib-crown,diamonds,pearl,no-cuts,flush,mirror-pool,quiet,by-day"),
    ("atomium", "Atomium", "Brussels", "landmark", 102, 100, "atom,seamless,polished,no-cuts,flush,landscape,quiet,by-day"),
    ("seattle", "Central Library", "Seattle", "landmark", 56, 90, "platforms,diamonds,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("new-museum", "New Museum", "New York", "landmark", 53, 34, "shifted-boxes,seamless,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("allianz", "Allianz Arena", "Munich", "landmark", 50, 250, "bowl,cushions,pearl,no-cuts,flush,great-plaza,quiet,by-day"),
    ("dancing-house", "Dancing House", "Prague", "landmark", 40, 42, "dancers,seamless,fairface,scattered,flush,city-corner,quiet,by-day"),
    ("cctv", "CCTV Headquarters", "Beijing", "landmark", 234, 190, "bent-loop,diamonds,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("guangzhou-circle", "Guangzhou Circle", "Guangzhou", "landmark", 138, 140, "coin,sequins,gilt,no-cuts,flush,riverside,quiet,by-day"),
    ("biosphere", "Biosphere", "Montreal", "landmark", 62, 76, "globe,diamonds,titanium,no-cuts,flush,landscape,quiet,by-day"),
    ("sphere-vegas", "Sphere", "Las Vegas", "landmark", 112, 157, "globe,bands,black-skin,no-cuts,flush,city-corner,quiet,glow-lines"),
    ("interlace", "The Interlace", "Singapore", "landmark", 88, 250, "stacked-bars,bands,pearl,no-cuts,flush,landscape,quiet,by-day"),
    ("linked-hybrid", "Linked Hybrid", "Beijing", "landmark", 68, 220, "bridged-towers,seamless,titanium,no-cuts,flush,mirror-pool,quiet,by-day"),
    ("water-cube", "National Aquatics Centre", "Beijing", "landmark", 31, 177, "clear-box,cushions,titanium,no-cuts,flush,great-plaza,quiet,by-day"),
    ("soumaya", "Museo Soumaya", "Mexico City", "landmark", 46, 70, "waist,sequins,titanium,no-cuts,grand-steps,city-corner,quiet,by-day"),
    ("tenerife", "Auditorio de Tenerife", "Santa Cruz de Tenerife", "landmark", 58, 110, "great-wave,seamless,pearl,no-cuts,stone-table,harbour,quiet,by-day"),
    ("oculus", "World Trade Center Oculus", "New York", "landmark", 46, 110, "wings,glass-ribs,pearl,no-cuts,flush,city-corner,quiet,by-day"),
    ("nautilus-house", "Nautilus House", "Naucalpan", "landmark", 10, 30, "snail,seamless,pearl,no-cuts,flush,landscape,quiet,by-day"),
    ("nakagin", "Nakagin Capsule Tower", "Tokyo", "landmark", 54, 45, "capsule-towers,seamless,pearl,no-cuts,flush,city-corner,quiet,by-day"),
    ("wangjing", "Wangjing SOHO", "Beijing", "landmark", 200, 250, "pebbles,bands,titanium,no-cuts,flush,city-corner,quiet,by-day"),
    ("neuschwanstein", "Neuschwanstein Castle", "Schwangau", "keep", 5, 130, "ridge-castle,rock-crag,gabled-palas,round-towers,cone-roofs,twin-gate,white-render,romanesque,bare-ward"),
    ("chambord", "Chateau de Chambord", "Loir-et-Cher", "keep", 3, 160, "grand-chateau,wet-moat,chateau-block,round-towers,cone-roofs,tower-gate,pale-tufa,renaissance,court-gardens"),
    ("himeji", "Himeji Castle", "Himeji", "keep", 5, 130, "stone-bases,level-park,tenshu,square-towers,swept-tiles,timber-gate,white-plaster,sengoku,ward-orchard"),
    ("carcassonne", "Cite de Carcassonne", "Carcassonne", "keep", 4, 200, "walled-town,level-park,great-keep,round-towers,cone-roofs,twin-gate,grey-ashlar,gothic,ward-village"),
    ("alhambra", "Alhambra", "Granada", "keep", 3, 120, "court-palace,rock-crag,great-keep,square-towers,crenels,iwan-gate,ochre-earth,moorish,water-channels"),
    ("taj-mahal", "Taj Mahal", "Agra", "keep", 3, 170, "garden-tomb,level-park,iwan-tomb,minarets,chhatris,iwan-gate,white-marble,mughal,water-channels"),
    ("eilean-donan", "Eilean Donan Castle", "Dornie", "keep", 4, 70, "hill-ward,lake-isle,great-keep,square-towers,crenels,tower-gate,grey-ashlar,romanesque,bare-ward"),
    ("bodiam", "Bodiam Castle", "East Sussex", "keep", 2, 60, "four-square,wet-moat,open-ward,round-towers,machicolated,twin-gate,grey-ashlar,gothic,bare-ward"),
    ("krak", "Krak des Chevaliers", "Homs", "keep", 4, 140, "concentric,rock-crag,drum-keep,round-towers,crenels,tower-gate,honey-ashlar,romanesque,bare-ward"),
    ("mont-saint-michel", "Mont Saint-Michel", "Normandy", "keep", 5, 190, "mount-abbey,lake-isle,minster,round-towers,crenels,tower-gate,grey-ashlar,gothic,ward-village"),
    ("hagia-sophia", "Hagia Sophia", "Istanbul", "keep", 3, 130, "domed-precinct,level-park,half-domes,minarets,cone-roofs,tower-gate,honey-ashlar,byzantine,ward-orchard"),
    ("potala", "Potala Palace", "Lhasa", "keep", 7, 230, "hill-palace,rock-crag,white-palace,square-towers,balustraded,timber-gate,white-oxblood,tibetan,bare-ward"),
    ("saint-basil", "Saint Basil's Cathedral", "Moscow", "keep", 5, 80, "chapel-cluster,level-park,tent-spire,belfries,steeples,tower-gate,many-colours,byzantine,bare-ward"),
    ("chenonceau", "Chateau de Chenonceau", "Loire Valley", "keep", 3, 100, "river-gallery,river-bank,chateau-block,round-towers,cone-roofs,tower-gate,pale-tufa,renaissance,court-gardens"),
    // Quarters of a whole town block.
    ("utopia-umea", "Utopia", "Umea", "city-quarter", 9, 121, "forsete-block,cross-passage,light-slot,pale-render-grid,roof-townhouses,court-homes,corner-hotel,birch-court,esplanade-front,deep-winter,nordic-pale,bowling-anchor"),
    ("vaven", "Vaven", "Umea", "city-quarter", 7, 96, "wedge-block,single-passage,canted-void,birch-bands,curved-crown,bare-roof,low-block,glazed-court,quay-front,blue-hour,dark-terrazzo,library-anchor"),
    ("glitne", "Glitne", "Umea", "city-quarter", 11, 118, "forsete-block,cross-passage,oval-void,black-seam-curve,curved-crown,stepped-homes,stepped-tower,deck-court,esplanade-front,white-night,brass-and-green,gym-anchor"),
    ("arkitekthogskolan", "Umea School of Architecture", "Umea", "city-quarter", 5, 78, "long-block,diagonal-cut,ravine-void,larch-fins,saw-lights,bare-roof,low-block,paved-court,quay-front,late-thaw,raw-concrete,library-anchor"),
    ("kungspassagen", "Kungspassagen", "Umea", "city-quarter", 6, 121, "forsete-block,triple-passage,paired-voids,brick-piers,attic-gables,mews-homes,low-block,paved-court,market-square,autumn-gold,warm-oak-mall,market-hall"),
    ("nordstan", "A northern galleria", "Gothenburg", "city-quarter", 8, 210, "broad-block,ring-walk,stepped-void,limestone-frames,seam-pitch,twin-slab-homes,centre-office,water-court,tram-street,late-thaw,white-gallery,cinema-anchor"),
    // Castles read as a recipe of the same rules that make the random ones.
    // The sizes and the number of storeys are estimated from what is widely
    // published and were not checked against a survey, so they are studies of
    // the idea and not models of the works themselves.
    ("after-hedingham", "After Hedingham Castle", "Essex", "castle-grown", 4, 110, "plain-moat,square-keep,norman-gothic,well-stables,twin-gate,crenels,grey-ashlar,wall-chambers,lordly"),
    ("after-bodiam", "After Bodiam Castle", "East Sussex", "castle-grown", 3, 46, "plain-moat,square-keep,water-castle,well-stables,twin-gate,machicolated,grey-ashlar,undercrofts,lordly"),
    ("after-carcassonne", "After the Cite de Carcassonne", "Carcassonne", "castle-grown", 4, 230, "rock-knoll,square-keep,concentric,village-ward,barbican,cone-roofs,grey-ashlar,mural-ways,garrison"),
    ("after-krak", "After Krak des Chevaliers", "Homs", "castle-grown", 5, 140, "hill-spur,round-keep,concentric,well-stables,bent-gate,machicolated,honey-ashlar,undercrofts,monastic"),
    ("after-eltz", "After Burg Eltz", "Wierschem", "castle-grown", 7, 70, "river-bend,tower-house,rhine-toll,kitchen-court,gate-tower,steep-slate,rough-rubble,wall-chambers,lordly"),
    ("after-neuschwanstein", "After Neuschwanstein", "Schwangau", "castle-grown", 6, 130, "mountain-shoulder,rock-tower,romantic,chapel-ward,gate-tower,steep-slate,white-render,library-tower,princely"),
    ("after-himeji", "After Himeji Castle", "Himeji", "castle-grown", 6, 185, "plain-moat,square-keep,tenshu,garden-ward,bent-gate,swept-tiles,white-plaster,undercrofts,garrison"),
    ("after-alhambra", "After the Alhambra", "Granada", "castle-grown", 3, 175, "hill-spur,square-keep,alcazar,garden-ward,bent-gate,crenels,ochre-earth,gallery-court,princely"),
    ("after-mehrangarh", "After Mehrangarh", "Jodhpur", "castle-grown", 5, 205, "rock-knoll,rock-tower,palace-ward,tilt-yard,ramp-gate,terrace-walk,red-sandstone,gallery-court,princely"),
    ("bran", "Bran Castle", "Bran", "keep", 4, 60, "hill-ward,rock-crag,gabled-palas,round-towers,cone-roofs,twin-gate,white-claytile,romanesque,bare-ward"),
];

pub const GRAMMARS: &[&Grammar] = &[&burg::GRAMMAR, &bridge::GRAMMAR, &arcology::GRAMMAR, &space::GRAMMAR, &estate::GRAMMAR, &fuse::GRAMMAR, &crag::GRAMMAR, &hall::GRAMMAR, &landmark::GRAMMAR, &keep::GRAMMAR, &chamber::GRAMMAR, &dread::MINSTER, &dread::CITADEL, &newcast::NEWCASTLE, &crate::dream::GRAMMAR, &crate::cave::GRAMMAR, &quarter::GRAMMAR, &crate::real::GRAMMAR, &crate::parti::GRAMMAR];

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
