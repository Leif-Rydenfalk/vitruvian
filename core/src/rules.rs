//! The rule book. Each rule has a source, and says whether the generator
//! measures finished buildings against it, builds by it, or treats it as a
//! convention for which no authority is claimed.

#[derive(Clone, Copy, PartialEq)]
pub enum Use {
    /// Measured on the finished model and reported.
    Checked,
    /// Followed by construction.
    Built,
    /// A design habit of this generator, with no authority behind it.
    Convention,
}

pub struct Rule {
    pub id: &'static str,
    pub topic: &'static str,
    pub text: &'static str,
    pub bound: f64,
    pub unit: &'static str,
    /// True if the measured value may not exceed the bound.
    pub low: bool,
    pub usage: Use,
    pub source: &'static str,
}

const IBC: &str = "2021 Seattle Building Code ch. 10 (IBC 2021 with local amendments), ";
const S: &str = "seattle.gov 2021SBCChapter10.pdf";

macro_rules! rules {
    ($($id:literal $topic:literal $text:literal $bound:literal $unit:literal $low:literal $usage:ident $source:literal;)*) => {
        pub const RULES: &[Rule] = &[$(Rule {
            id: $id, topic: $topic, text: $text, bound: $bound, unit: $unit, low: $low,
            usage: Use::$usage, source: $source,
        }),*];
    };
}

rules! {
    "struct.floor" "Structure" "A floor that spans from support to support fits between the ceiling below and the floor above, by strength and by L/360 for live load and L/240 in all" 1.0 "ratio" true Checked "NYC Building Code 2022 table 1604.3, table 1607.1; ACI 318-19 table 7.3.1.1 as quoted by ideCAD; Hem-Fir No. 2 values of the NDS as quoted by Purdue CE 479";
    "struct.beam" "Structure" "Each beam carries its load by strength, and bends less than L/360 under live load and L/240 in all" 1.0 "ratio" true Checked "NYC Building Code 2022 table 1604.3, table 1607.1; ACI 318-19 table 7.3.1.1 as quoted by ideCAD; Hem-Fir No. 2 values of the NDS as quoted by Purdue CE 479; deep beams span at most four times their height by ACI 318-19 section 9.9.1.1 as quoted on eng-tips.com; their shear limit of 10 root f'c (9.9.2.1) and the bending of concrete girders are from memory and still to be confirmed; the ring of a stone arch is ours";
    "struct.roof" "Structure" "The same for the roof, at 20 psf, L/240 and L/180" 1.0 "ratio" true Checked "NYC Building Code 2022 table 1604.3, table 1607.1";
    "struct.wall" "Structure" "Each bearing wall can be built in the thickness it was drawn with, for the weight that reaches it" 1.0 "ratio" true Checked "Brick Industry Association Technical Note 42 tables 2 and 3 (ACI 530 chapter 9); ACI 318 section 14.5 as quoted by StructurePoint; NDS column formula as quoted by Purdue CE 479";
    "struct.column" "Structure" "Each column can carry the weight that reaches it" 1.0 "ratio" true Checked "ACI 318 table 22.4.2 as quoted by the University of Michigan; AISC 360 section E3 as quoted by bgstructuralengineering.com; steel at most 6 percent, inside the 8 percent of ACI 318-19 as quoted by ideCAD";
    "struct.path" "Structure" "Every floor finds a support and every column stands on something, down to the ground" 1.0 "ratio" false Checked "NYC Building Code 2022 section 1609.1.4, continuous load paths";
    "struct.brace" "Structure" "Bracing walls each way are at least 40 percent of the long side of the building, on every storey, or steel portals carry the whole push; for timber walls this is our convention" 1.0 "ratio" false Checked "Brick Industry Association Technical Note 42 (ACI 530 section 9.3); timber panels at least 48 in long by the California Building Code section 2308.6.4 as amended by Palo Alto";
    "struct.overturn" "Structure" "Six tenths of the weight holds the building down against the wind" 1.0 "ratio" false Checked "NYC Building Code 2022 equation 16-19, table 1609.3, section 1609.1.3; ASCE 7-16 chapter 27 as quoted by SkyCiv";
    "struct.drift" "Structure" "Sway in the wind at most 1/400 of the height" 0.0025 "ratio" true Convention "Ours, after common practice; no authority was read";
    "stair.riser" "Stairs" "Riser at most 7 in" 0.178 "m" true Checked "IBC 2021 1011.5.2";
    "stair.riser.min" "Stairs" "Riser at least 4 in" 0.102 "m" false Checked "IBC 2021 1011.5.2";
    "stair.tread" "Stairs" "Tread at least 11 in" 0.279 "m" false Checked "IBC 2021 1011.5.2";
    "stair.width" "Stairs" "Exit stair at least 44 in wide" 1.118 "m" false Checked "IBC 2021 1011.2";
    "stair.flight" "Stairs" "No flight rises more than 12 ft between landings" 3.658 "m" true Checked "IBC 2021 1011.8";
    "stair.headroom" "Stairs" "Headroom at least 80 in" 2.032 "m" false Checked "IBC 2021 1011.3";
    "home.riser" "Stairs" "Riser inside a dwelling at most 7 3/4 in" 0.197 "m" true Checked "IBC 2021 1011.5.2 exception 3; IRC";
    "home.tread" "Stairs" "Tread inside a dwelling at least 10 in" 0.254 "m" false Checked "IBC 2021 1011.5.2 exception 3; IRC";
    "guard.height" "Stairs" "Guards at least 42 in high" 1.067 "m" false Checked "IBC 2021 1015.3";
    "exit.count" "Escape" "Exits per storey, as a share of the number required by occupant load" 1.0 "ratio" false Checked "IBC 2021 1006.2.1, 1006.3.3";
    "exit.travel.business" "Escape" "Travel to an exit in a sprinklered office at most 300 ft" 91.44 "m" true Checked "IBC 2021 table 1017.2";
    "exit.travel" "Escape" "Travel to an exit in other sprinklered buildings at most 250 ft" 76.2 "m" true Checked "IBC 2021 table 1017.2";
    "exit.connected" "Escape" "Every room reaches an exit through doors" 1.0 "ratio" false Checked "IBC 2021 1003, 1016";
    "exit.deadend" "Escape" "Dead-end corridor at most 20 ft" 6.096 "m" true Checked "IBC 2021 1020.5";
    "roof.covers" "Shelter" "A roof over every room on the top storey, following the same outline as its walls" 1.0 "ratio" false Convention "Ours: the roof slab is measured against the floor area it stands over";
    "corridor.width" "Escape" "Corridor at least 44 in wide" 1.118 "m" false Checked "IBC 2021 table 1020.3";
    "corridor.school" "Escape" "School corridor at least 72 in wide" 1.829 "m" false Checked "IBC 2021 table 1020.3";
    "corridor.hospital" "Escape" "Corridor for moving beds at least 96 in wide" 2.438 "m" false Checked "IBC 2021 table 1020.3";
    "load.business" "Occupancy" "Offices: 150 sq ft gross per person" 13.94 "m2" false Built "IBC 2021 table 1004.5";
    "load.residential" "Occupancy" "Dwellings and hotels: 200 sq ft gross per person" 18.58 "m2" false Built "IBC 2021 table 1004.5";
    "load.classroom" "Occupancy" "Classrooms: 20 sq ft net per person" 1.86 "m2" false Built "IBC 2021 table 1004.5";
    "load.hospital" "Occupancy" "Inpatient treatment: 240 sq ft gross per person" 22.3 "m2" false Built "IBC 2021 table 1004.5";
    "door.clear" "Access" "Doors at least 32 in clear" 0.815 "m" false Checked "ADA 2010 404.2.3";
    "route.width" "Access" "Accessible route at least 36 in wide" 0.915 "m" false Checked "ADA 2010 403.5.1";
    "turn.circle" "Access" "Turning space 60 in across" 1.525 "m" false Built "ADA 2010 304.3.1";
    "ramp.slope" "Access" "Ramp no steeper than 1:12" 0.08334 "ratio" true Checked "ADA 2010 405.2";
    "ramp.rise" "Access" "One ramp run rises at most 30 in" 0.76 "m" true Checked "ADA 2010 405.6";
    "lift.car" "Access" "Lift car at least 80 in wide with a centred door" 2.03 "m" false Checked "ADA 2010 table 407.4.1";
    "lift.door" "Access" "Centred lift door at least 42 in clear" 1.065 "m" false Checked "ADA 2010 table 407.4.1";
    "room.area" "Dwelling" "Habitable room at least 70 sq ft" 6.5 "m2" false Checked "IRC R304; IPMC 404";
    "room.side" "Dwelling" "Habitable room at least 7 ft in each direction" 2.134 "m" false Checked "IRC R304";
    "room.height" "Dwelling" "Habitable ceiling at least 7 ft" 2.134 "m" false Checked "IRC R305";
    "room.glazing" "Dwelling" "Glazing at least 8 percent of floor area" 0.08 "ratio" false Checked "IRC R303.1";
    "home.through" "Dwelling" "No bedroom or bathroom is the only way to another room" 1.0 "ratio" false Checked "IPMC 2024 404.4.2";
    "home.wc" "Dwelling" "Toilet and basin on the storey of each bedroom, or the next one" 1.0 "ratio" false Checked "IPMC 2024 404.4.3";
    "home.hall" "Dwelling" "Hallway at least 3 ft wide" 0.914 "m" false Checked "IRC R311.6";
    "home.living" "Dwelling" "Living room at least 120 sq ft" 11.15 "m2" false Checked "IPMC 2024 table 404.5";
    "home.span" "Dwelling" "Floor beams reach 3.8 m in earth, 4.9 in timber and brick, 7.5 in concrete, 9 in steel; wider rooms get a girder" 4.9 "m" true Convention "Design habit; real spans depend on section, grade and load";
    "home.escape" "Dwelling" "Bedroom window area at least 5.7 sq ft, which an escape opening needs clear" 0.53 "m2" false Checked "IRC R310, as quoted by US city handouts; clear opening, sill and hinges are not measured";
    "pool.barrier" "Grounds" "Pool barrier at least 48 in high" 1.219 "m" false Checked "ISPSC 305.2.1, as quoted by Douglas County, Colorado";
    "pool.gate" "Grounds" "Pool gate closes and latches by itself, and opens away from the water" 1.0 "ratio" false Built "ISPSC 305.3, as quoted by Chelan County, Washington";
    "lot.wall" "Grounds" "Buildings at least 5 ft from the plot line" 1.524 "m" false Checked "Commonly given for walls without a fire rating (IRC table R302.1); not checked on the table";
    "exit.apart" "Escape" "Two exits at least a third of the diagonal apart, with sprinklers" 0.3333 "ratio" false Checked "NYC Building Code 2022 1007.1.1";
    "exit.one" "Escape" "One exit only up to 2,000 sq ft of flats on a storey" 185.8 "m2" true Checked "NYC Building Code 2022 1006.3.2 item 7";
    "exit.one.storeys" "Escape" "One exit only in flats of at most six storeys" 6.0 "storeys" true Checked "NYC Building Code 2022 1006.3.2 item 7";
    "zone.lot" "Zoning" "Nothing stands outside the lot, trims apart" 0.25 "m" true Checked "New York City Zoning Resolution 23-311; trims up to 0.2 m are assumed to be allowed";
    "zone.far" "Zoning" "Floor area by land, as the district allows" 2.0 "ratio" true Checked "New York City Zoning Resolution 23-21, 23-22";
    "zone.height" "Zoning" "Roof below the greatest height of the district" 16.76 "m" true Checked "New York City Zoning Resolution 23-421, 23-422, 23-432";
    "zone.setback" "Zoning" "Above the front wall, 10 ft back on a wide street and 15 ft on a narrow one" 3.048 "m" false Checked "New York City Zoning Resolution 23-423, 23-433";
    "zone.wall" "Zoning" "Front wall within 8 ft of a wide street, 10 ft of a narrow one" 2.438 "m" true Checked "New York City Zoning Resolution 23-431";
    "zone.front" "Zoning" "Front yard as the district asks" 3.048 "m" false Checked "New York City Zoning Resolution 23-321";
    "zone.rear" "Zoning" "Rear yard of 20 or 30 ft, less on shallow lots, never below 10 ft" 3.048 "m" false Checked "New York City Zoning Resolution 23-342";
    "zone.side" "Zoning" "An open strip at a side is at least 5 ft wide" 1.524 "m" false Checked "New York City Zoning Resolution 23-332, 23-333";
    "zone.cover" "Zoning" "Share of the lot that is covered" 0.8 "ratio" true Checked "New York City Zoning Resolution 23-361, 23-362";
    "zone.homes" "Zoning" "One home for each 680 sq ft of floor area allowed" 1.0 "homes" true Checked "New York City Zoning Resolution 23-52";
    "zoning.plane" "City" "1916 height plane: 1.5 x street width, then 3 ft up per foot of setback" 1.0 "ratio" true Checked "New York 1916 Zoning Resolution s.8(c)";
    "zoning.tower" "City" "1916 tower: unlimited height on 25 percent of the lot" 0.25 "ratio" true Checked "New York 1916 Zoning Resolution s.9(d)";
    "plan.sthlm.street" "City" "Stockholm: a street of at least 60 Swedish feet (18 m), 40 feet (12 m) by exception, and a corner cut of at least 2.4 m" 18.0 "m" false Built "Swedish building statute of 1874 (byggnadsstadga 1874), sections on street width and cut corners. Read only in quotation, at walkingstockholm.blogspot.com, A planning code disguised as a building code, April 2020, which names the archive copies; the statute itself was not read";
    "plan.sthlm.height" "City" "Stockholm: no building above 65 feet (19.8 m), at most five storeys over the ground, and no roof steeper than 45 degrees" 19.8 "m" true Built "Height and roof angle from Stockholm's own building order of 1876 (Stockholms byggnadsordning 1876); the five storeys from the Swedish building statute of 1874. Both read only in quotation at walkingstockholm.blogspot.com, A planning code disguised as a building code, April 2020";
    "plan.sthlm.court" "City" "Stockholm: a courtyard of at least half the built area and at least 12 m across" 12.0 "m" false Built "Swedish building statute of 1874 (byggnadsstadga 1874), read only in quotation at walkingstockholm.blogspot.com, April 2020";
    "plan.umea.lane" "City" "Umea: fire lanes 30 feet (8.9 m) wide and streets planted with birch, after the fire of 25 June 1888" 8.9 "m" false Built "The town plan of 1889 for Umea, as described in Swedish Wikipedia, Stadsbranden i Umea, after Mariann Ahnlund, Gatunamn i Umea 1758-1937, Umea University 1973; the plan itself was not read. The width of the esplanades is our estimate from maps";
    "plan.paris.height" "City" "Paris: a facade follows the width of its street, 12, 15, 18 or 20 m, and 20 m where the street is over 20 m" 20.0 "m" true Built "The table of the decree of 23 July 1884 and the regulation of 27 July 1859, as given in French Wikipedia, Reglements d'urbanisme de Paris, after Bernard Landau and C. Mignot; the decrees themselves were not read";
    "plan.paris.storey" "City" "Paris: no storey under 2.60 m, and the roof under a circular arc from the eaves" 2.6 "m" false Built "Haussmann's smallest storey height from the regulation of 27 July 1859 and the roof arc from the decree of 23 July 1884, as given in French Wikipedia, Reglements d'urbanisme de Paris; the decrees themselves were not read";
    "plan.cerda.block" "City" "Barcelona: blocks 113.3 m square with corners cut at 45 degrees as a chamfer 15 m long, streets of 20, 30 and 60 m, and 20 m of height" 113.3 "m" false Built "Cerda's plan of 1859 for Barcelona, as given in English Wikipedia, Cerda Plan, after Permanyer and others; the plan itself was not read. The height was first 16 m and was argued up to 20 m";
    "plan.amsterdam.plot" "City" "Amsterdam: canal plots from 18 to 26 Amsterdam feet, that is 5.06 to 7.3 m, a foot being 28.13 cm" 5.06 "m" false Built "The decision of 5 March 1613 on the canal belt, as given in English Wikipedia, Canal house, after Herman Janse, Building Amsterdam, 1994; the decision itself was not read. The width of the water and of the quays is our estimate from maps";
    "plan.ny.grid" "City" "New York: numbered streets 60 feet wide about 200 feet apart, fifteen crosstown streets of 100 feet, and lots 25 by 100 feet" 18.3 "m" false Built "The Commissioners' Plan of 1811 for Manhattan, as given in English Wikipedia, Commissioners' Plan of 1811, after Koeppel and the Encyclopedia of New York City; the plan itself was not read";
    "lift.area" "Towers" "About one lift per 45,000 sq ft of offices" 4181.0 "m2" true Checked "Rule of thumb from teaching slides (Tall Buildings: Core Design); not a code";
    "lease.span" "Towers" "Core to glass about 42 ft for private offices" 12.8 "m" true Checked "Urban Land Institute, Pillars of Design; a recommendation";
    "order.eustyle" "Classical" "Eustyle: gaps of 2 1/4 diameters, and 3 at the centre" 2.25 "diameters" false Built "Vitruvius III.3.6 (tr. Morgan)";
    "order.pycnostyle" "Classical" "Pycnostyle: gaps of 1 1/2 diameters, columns 10 diameters high" 1.5 "diameters" false Built "Vitruvius III.3.2, 3.10";
    "order.systyle" "Classical" "Systyle: gaps of 2 diameters, columns 9 1/2 high" 2.0 "diameters" false Built "Vitruvius III.3.2, 3.10";
    "order.diastyle" "Classical" "Diastyle: gaps of 3 diameters, columns 8 1/2 high" 3.0 "diameters" false Built "Vitruvius III.3.4, 3.10";
    "order.flank" "Classical" "Twice as many gaps along the side as across the front" 2.0 "ratio" false Checked "Vitruvius III.4.3";
    "order.steps" "Classical" "An odd number of steps in front" 1.0 "odd" false Checked "Vitruvius III.4.4";
    "order.pediment" "Classical" "Pediment one ninth as high as it is wide" 0.1111 "ratio" false Built "Vitruvius III.5.12";
    "order.ratio" "Classical" "Tuscan 7, Doric 7, Ionic 9, Corinthian 10, Composite 10 diameters" 7.0 "diameters" false Built "Usual later ratios (Wikipedia, Classical order); surviving buildings vary widely";
    "song.raise" "East Asia" "Ridge raised 1/3 or 1/4 of the span between eave purlins" 0.25 "ratio" false Built "Yingzao fashi (1103), juzhe, as given by A. I-k. Li and others";
    "song.bend" "East Asia" "Purlins lowered 1/10 of the raise, then half as much each time" 0.1 "ratio" true Built "Yingzao fashi (1103), juzhe, as given by A. I-k. Li and others";
    "ken.module" "East Asia" "Rooms in whole mats of about 0.91 x 1.82 m" 0.91 "m" false Built "Chukyoma tatami size (Wikipedia, Tatami)";
    "roof.thatch" "Roofs" "Grass thatch at 1:1 or steeper, better 1:0.6" 1.0 "slope" false Checked "FAO, Farm structures (S1250E)";
    "roof.tile" "Roofs" "Clay tile at 4:12 or steeper on one underlay" 0.3333 "slope" false Checked "IBC minimum as given by roofonline.com";
    "roof.slate" "Roofs" "Slate at 4:12 or steeper" 0.3333 "slope" false Checked "IBC minimum as given by roofonline.com";
    "cave.roof" "Cave lounges" "Where people stand, the rock is high enough to walk under" 2.29 "m" false Checked "2021 International Building Code, section 1208.2: a ceiling is at least 2.29 m high";
    "dream.inside" "Dream cities" "Every tier lies wholly inside the tier below" 1.0 "ratio" false Convention "Ours, after pictures of terraced citadels";
    "dream.shrink" "Dream cities" "Every tier is smaller than the tier below" 0.97 "ratio" true Convention "Ours, after pictures of terraced citadels";
    "dream.crown" "Dream cities" "The crown stands at least a tenth higher over the lowest tier than anything else" 1.1 "ratio" false Convention "Ours: one skyline with one highest point";
    "dream.way" "Dream cities" "The way from the bridge to the door of the crown is whole and nothing stands on it" 1.0 "ratio" false Convention "Ours; its stairs and ramps are held to the stair and ramp rules";
    "dream.gate" "Dream cities" "The gate leaves room for people to pass both ways" 2.4 "m" false Convention "Ours";
    "gothic.nave" "Medieval" "Nave about three times as high as wide, as at Amiens" 3.0 "ratio" false Convention "Commonly said of Amiens; not checked on a survey";
    "burgage.plot" "Medieval" "Town plots narrow on the street and deep behind" 5.0 "ratio" false Convention "Shape from Wikipedia, Burgage; the ratio is ours";
    "pyramid.slope" "Ancient" "Great Pyramid slope 14 up in 11 across" 1.2727 "slope" false Convention "Commonly given as a seked of 5 1/2 palms";
    "storey.office" "Towers" "Office storeys about 4 m floor to floor" 4.0 "m" false Convention "Design habit; no authority found";
    "space.spin" "Space" "A habitat turns at most twice a minute" 2.0 "rpm" true Checked "A comfort limit often given, with no authority found; the 1975 NASA and Stanford study settled on about 1";
    "se.exit.count" "Sweden" "Exit doors per storey, as a share of the number that the occupant load needs: two up to 600 people, three up to 1,000, four above" 1.0 "ratio" false Checked "Boverkets foreskrifter och allmanna rad om sakerhet i handelse av brand i byggnader, BFS 2024:7, 7 kap. 9 par.";
    "se.exit.apart" "Sweden" "Independent exit doors stand at least 5 m apart" 5.0 "m" false Checked "BFS 2024:7, 7 kap. 9 par., last paragraph: Byggnader ska vara utformade sa att avstandet mellan oberoende utrymningsdorrar ar minst 5 meter";
    "se.exit.travel.shop" "Sweden" "Travel to an exit door in a shop or assembly room, 30 m for class 2B, with the third more that a sprinklered compartment allows; measured with right-angled turns" 40.0 "m" true Checked "BFS 2024:7, 7 kap. 19 par. and 21 par.; the engine assumes the sprinklers that 21 par. requires";
    "se.exit.travel.work" "Sweden" "Travel to an exit door in offices and homes, 45 m for classes 1 and 3, with the third more that a sprinklered compartment allows" 60.0 "m" true Checked "BFS 2024:7, 7 kap. 19 par. and 21 par.; the engine assumes the sprinklers that 21 par. requires";
    "se.exit.shared.shop" "Sweden" "Shared part of the way out of a shop or assembly room, 15 m for class 2B plus a third for sprinklers" 20.0 "m" true Checked "BFS 2024:7, 7 kap. 20 par. and 21 par.; measured here from the far corner of the room to its door";
    "se.exit.door" "Sweden" "Clear width of an exit door that more than 150 people use" 1.15 "m" false Checked "BFS 2024:7, 7 kap. 27 par.: Fri bredd ska vara minst 1,15 meter om de betjanar fler an 150 personer";
    "se.exit.passage" "Sweden" "Clear width of a way out that more than 150 people use" 1.2 "m" false Checked "BFS 2024:7, 7 kap. 28 par.: Fri bredd ska vara minst 1,20 meter om de betjanar fler an 150 personer";
    "se.door.clear" "Sweden" "Clear opening at least 0.80 m" 0.8 "m" false Checked "Boverkets foreskrifter om byggnaders tillganglighet och anvandbarhet, BFS 2024:12, 1 kap. 6 par.";
    "se.home.door" "Sweden" "Clear opening inside a dwelling at least 0.76 m" 0.76 "m" false Checked "BFS 2024:12, 1 kap. 6 par., second paragraph";
    "se.turn" "Sweden" "A wheelchair turns in a circle 1.50 m across, or 1.30 m inside a dwelling" 1.5 "m" false Checked "BFS 2024:12, 1 kap. 6 par.";
    "se.daylight" "Sweden" "Window glass at least 10 percent of the floor area, the rule of thumb that stands for a daylight factor of 1.0 percent over half the room" 0.10 "ratio" false Checked "Boverkets foreskrifter om skydd med hansyn till hygien, halsa och miljo, BFS 2024:8, 4 kap. 1 par.; the 10 percent is Boverket's schablonvarde for that factor, not the regulation itself";
    "se.stair.tread" "Sweden" "Going of a step indoors at least 0.25 m" 0.25 "m" false Checked "Boverkets foreskrifter och allmanna rad om sakerhet vid anvandning av byggnader, BFS 2024:9; the 0.25 m indoors and 0.30 m outdoors are Boverket's general advice";
    "se.lift.homes" "Sweden" "Homes above the second storey are reached by a lift" 1.0 "ratio" false Checked "Plan- och byggforordning (2011:338) 3 kap. 18 par.: a dwelling need not be reached by a lift if the building has fewer than three storeys";
    "load.mercantile" "Occupancy" "Shops: 60 sq ft gross per person" 5.57 "m2" false Built "IBC 2021 table 1004.5";
    "storey.home" "Dwelling" "Dwelling storeys about 3 m floor to floor" 3.0 "m" false Convention "Design habit; no authority found";
    "furnish.door" "Interiors" "Floor kept clear in front of a door, so it swings and a person passes" 0.9 "m" false Built "Design habit; ADA 2010 404.2.4 gives manoeuvring clearances at accessible doors, which this is not";
    "furnish.route" "Interiors" "A way kept clear round every piece of furniture" 0.3 "m" false Convention "Design habit, after the 36 in accessible route of ADA 2010 403.5.1, which this is not";
    "furnish.pitch" "Interiors" "Table for each place at dinner" 0.6 "m" false Convention "Common table setting; no authority found";
    "furnish.bedside" "Interiors" "Clear floor along one side of a bed" 0.6 "m" false Convention "Design habit; no authority found";
    "furnish.reach" "Interiors" "Clear floor in front of a drawer or a cupboard door" 0.45 "m" false Convention "Design habit; no authority found";
    "furnish.talk" "Interiors" "Seats that face one another stand no further apart than this" 2.7 "m" true Convention "Common advice on seating groups; no authority found";
    "use.group" "Services" "Every building states the use it is put to, as the occupancy groups of the building code name it" 1.0 "ratio" false Checked "IBC 2021 302.1 and ch. 3, read in the Illinois adoption of the IBC 2021 on up.codes";
    "fire.height" "Fire" "Height within what the construction type allows for the use, with sprinklers" 25.9 "m" true Checked "IBC 2021 504.3 and table 504.3, read on up.codes (Illinois, IBC 2021); the bound shown is type II-A, and the engine reads the column of the type it states";
    "fire.storeys" "Fire" "Storeys within what the construction type allows for the use, with sprinklers" 5.0 "storeys" true Checked "IBC 2021 504.4 and table 504.4, read on up.codes (Illinois, IBC 2021); unlimited for type I-A";
    "fire.area" "Fire" "Floor area of one storey within what the construction type allows, with sprinklers" 6689.0 "m2" true Checked "IBC 2021 506.2 and table 506.2, SM column, read on up.codes (Illinois, IBC 2021); measured on the net area of the rooms, which is less than the gross area, and the frontage increase of 506.3 is not taken";
    "fire.stair.rating" "Fire" "Exit stair shafts rated 2 hours where they join four storeys or more, and 1 hour below that" 2.0 "hours" false Built "WAC 51-50-1023, Washington State Building Code in force 1 July 2020, amending IBC 1023.2: not less than 2 hours where connecting four stories or more and not less than 1 hour where connecting less than four stories; the IBC text itself was not read";
    "fire.home.rating" "Fire" "Walls and floors between dwellings rated 1 hour, or half an hour where the building has sprinklers" 1.0 "hours" false Built "IBC 2021 708 and 711, as quoted by Simpson Gumpertz and Heger, Fire and smoke separations in the building code: not less than 1 hour, or half an hour where permitted for corridor walls or dwelling unit separation; the code text itself was not read";
    "fire.egress.stair" "Fire" "Exit stairs at least 0.3 in wide for each person on the storey" 0.0076 "m per person" false Checked "IBC 2021 1005.3.1, read on up.codes (Illinois, IBC 2021): a means of egress capacity factor of 0.3 inch (7.6 mm) per occupant; the 0.2 in of exception 1, which needs sprinklers and a voice alarm, is not taken";
    "fire.egress.door" "Fire" "Doors to the open air at least 0.2 in wide for each person on the storey" 0.0051 "m per person" false Checked "IBC 2021 1005.3.2, read on up.codes (Illinois, IBC 2021): a means of egress capacity factor of 0.2 inch (5.1 mm) per occupant";
    "fire.door.swing" "Fire" "Doors of rooms that hold 50 people or more are hung to swing in the way out" 1.0 "ratio" false Built "IBC 2021 1010.1.2.1, read on up.codes (Illinois, IBC 2021): doors shall swing in the direction of egress travel where serving a room or area with an occupant load of 50 or more";
    "fire.common.path" "Fire" "Common path of travel out of a room with one door only, with sprinklers" 30.48 "m" true Checked "IBC 2021 table 1006.2.1, read on up.codes (Illinois, IBC 2021): 75 ft for A, E, M, R-1 and I, 100 ft for B, F and S, 125 ft for R-2 and R-3; measured from the far corner of the room to its door, so the part of the way shared in a corridor beyond is not added";
    "fire.sprinkler" "Fire" "A sprinkler system where section 903.2 asks for one, and the engine states the assumption" 1.0 "ratio" false Built "IBC 2021 903.2.1 to 903.2.9, read on up.codes (Illinois, IBC 2021): Group R throughout, and 12,000 sq ft or 300 people for other uses";
    "fire.alarm" "Fire" "Smoke alarms in each room where people sleep and on each storey outside them" 1.0 "ratio" false Built "IBC 2021 907.2.11.1, read on up.codes (Illinois, IBC 2021): in sleeping areas, in every room in the path of the means of egress from the sleeping area, and in each story within the sleeping unit";
    "water.rooms" "Water" "Room enough in the toilet rooms for the toilets and basins that the number of people asks for" 2.0 "m2 per fixture" false Checked "Count from IPC 2021 table 403.1 and 403.1.1, read in the Utah Plumbing Code 2021 on up.codes: offices 1 toilet per 25 of the first 50 and per 50 above, basins 1 per 40 of the first 80 and per 80 above; schools 1 per 50; shops 1 per 500 and 1 per 750; halls, galleries and libraries 1 per 125 men, 1 per 65 women, basins 1 per 200. The 2 m2 of room for each fixture is ours, with no authority behind it. The viewer runs the columns of the table together, so the reading of which ratio is a toilet and which a basin is ours";
    "water.home" "Water" "A toilet, a basin and a bath or shower in every dwelling" 1.0 "rooms per dwelling" false Checked "IPC 2021 table 403.1, residential rows, read in the Utah Plumbing Code 2021 on up.codes: one fixture per dwelling unit, and one kitchen sink per dwelling unit; dwellings are counted here by their entrance halls or guest rooms";
    "water.fountain" "Water" "Drinking fountains by the number of people" 100.0 "people per fountain" true Built "IPC 2021 table 403.1, read in the Utah Plumbing Code 2021 on up.codes: 1 per 100 in offices and schools, 1 per 500 in halls and galleries, 1 per 1,000 in shops";
    "water.stack" "Water" "Wet rooms stand above one another or beside a shaft, so that the pipes run straight" 0.5 "share" false Convention "Our habit for the room that drains and risers need; no authority found. It is measured and reported in the facts, and no limit is applied";
    "air.openable" "Air" "Windows that open over at least 4 percent of the floor of a room aired by them" 0.04 "ratio" false Checked "IBC 2021 1202.5.1, read on up.codes (Illinois, IBC 2021): the openable area of the openings to the outdoors shall be not less than 4 percent of the floor area being ventilated. Half of the glass is taken to open, which is our habit and not the code";
    "air.outdoor" "Air" "Outdoor air for each room, so much for each person and so much for each square metre" 1.0 "ratio" false Built "IMC 2024 table 403.3.1.1, read in the Utah Mechanical Code 2024 on up.codes: offices 5 cfm a person and 0.06 cfm a square foot, classrooms 10 and 0.12, shops 7.5 and 0.12, halls 5 and 0.06, corridors 0.06; dwellings a third of their air each hour and never below 15 cfm a person";
    "air.ceiling" "Air" "Ceilings at least 7 ft 6 in where people work or gather" 2.286 "m" false Checked "IBC 2021 1208.2, read on up.codes (Illinois, IBC 2021): occupiable spaces, habitable spaces and corridors shall have a ceiling height of not less than 7 feet 6 inches (2286 mm); the 7 ft of bathrooms, kitchens and stores, and the 7 ft that the IRC gives dwellings, are measured by room.height instead";
    "air.plant" "Air" "Shafts, stairs and plant take about 3 percent of the floor area" 0.03 "ratio" false Convention "Our habit for the room that risers, stairs and plant need; no authority found. It is measured and reported in the facts, and no limit is applied";
    "energy.wall" "Energy" "Outside walls carry no more heat than the climate zone allows" 0.26 "W/m2K" true Checked "IECC 2021 table R402.1.2 for dwellings, as quoted in a study guide at open-exam-prep.com, so the code itself was not read: zone 5 walls 0.045 Btu/h ft2 F; and IECC 2024 table C402.1.2 for other uses, read in the Utah Energy Code 2024 on up.codes: zone 5 metal framed walls 0.055. One Btu/h ft2 F is taken as 5.678 W/m2K. The layers of the wall are stated, and its heat worked out from them with the surface resistances of ISO 6946 as they are commonly quoted; that standard was not read";
    "energy.roof" "Energy" "Roofs carry no more heat than the climate zone allows" 0.136 "W/m2K" true Checked "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com, so the code itself was not read: zone 5 ceilings 0.024 Btu/h ft2 F; and IECC 2024 table C402.1.2, read in the Utah Energy Code 2024 on up.codes: zone 5 roofs above deck 0.032. Worked out from the layers, as for the wall";
    "energy.floor" "Energy" "Ground floors carry no more heat than the climate zone allows" 0.187 "W/m2K" true Checked "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com, so the code itself was not read: zone 5 floors 0.033 Btu/h ft2 F; and IECC 2024 table C402.1.2, read in the Utah Energy Code 2024 on up.codes: zone 5 floors over joists 0.033. Worked out from the layers, as for the wall. Zones 1 and 2 are not measured, because the row was not read";
    "energy.glass" "Energy" "Windows of the kind that the climate zone asks for, and their heat carried into the energy file" 1.93 "W/m2K" true Built "IECC 2021 table R402.1.2 for dwellings, as quoted at open-exam-prep.com, so the code itself was not read: zone 5 fenestration 0.30 Btu/h ft2 F; and IECC 2024 table C402.5, read in the Utah Energy Code 2024 on up.codes: zones 4 to 6 fixed vertical fenestration 0.34. The glass is stated, not worked out from layers";
    "energy.wwr" "Energy" "The share of the outside wall that is glass is measured and reported" 0.4 "ratio" true Convention "Measured on the model and put in the facts and the report. No limit is applied, because the limit of IECC C402.4.1 was not read";
    "access.toilet" "Access" "A toilet room where a wheelchair can turn, in every building open to the public" 1.525 "m" false Checked "ADA 2010 standards, read at ada.gov: 213.2, where toilet rooms are provided, each toilet room shall comply with 603; 603.2.1, turning space complying with 304 shall be provided within the room; 304.3.1, the turning space shall be a space of 60 inches (1525 mm) diameter minimum. Measured here as the short side of the widest toilet room, which is a coarse stand-in for the circle";
    "access.route" "Access" "A lift or a ramp to every storey, where more than 3,000 square feet lie away from the entrance" 1.0 "ratio" false Checked "IBC 2021 1104.4, read on up.codes (Illinois, IBC 2021): at least one accessible route shall connect each accessible story, mezzanine and occupied roofs, with exception 1 for stories with an aggregate area of not more than 3,000 square feet above or below the accessible story. Detached one and two family dwellings are left out by 1103.2.3, read on the same page; row houses are left out here too, and the exceptions of 1107.7 were not read, so this engine does not measure them";
    "access.adaptable" "Access" "Every dwelling of a building with four or more is a Type B dwelling, and in a block of more than 20 at least 2 percent are Type A" 0.02 "share" false Built "IBC 2021 as adopted in Illinois, read on up.codes: 1108.6.2.2.2 for Type B units in four or more units, and 1108.6.2.2.1 for Type A units in Group R-2 with more than 20 units, at least 2 percent but not less than one. The model states the counts; it does not draw the clearances inside a unit";
    "play.zone" "Play" "A use zone of at least 6 ft (1.83 m) round every piece of equipment" 1.829 "m" false Checked "CPSC Public Playground Safety Handbook, publication 325, read at cpsc.gov/s3fs-public/325.pdf, 5.3.2.1.4 and figure 8: the use zone should extend a minimum of 6 feet in all directions from the perimeter of the stand alone climber. The same 6 ft is given for rockers (5.3.7), carousels (5.3.3.2), seesaws (5.3.5.3) and slides (5.3.6.5)";
    "play.zone.apart" "Play" "Where two use zones overlap, 6 ft between the items whose play surfaces are at most 30 in high, and 9 ft above that" 1.829 "m" false Checked "CPSC 325, 5.3.2.1.4, read at cpsc.gov/s3fs-public/325.pdf";
    "play.zone.swing" "Play" "Use zone in front of and behind a to-fro swing, at least twice the height of the pivot above the surface, and never overlapping another" 2.0 "ratio" false Checked "CPSC 325, 5.3.8.3.3: a minimum distance of twice the vertical distance from the pivot point and the top of the protective surface beneath it";
    "play.zone.slide" "Play" "Use zone past the end of a slide: 6 ft, and for a slide over 6 ft high as long as the slide is high, up to 8 ft" 1.829 "m" false Checked "CPSC 325, 5.3.6.5";
    "play.swing.frame" "Play" "Seat to the frame of the swing, at least 30 in" 0.762 "m" false Checked "CPSC 325, table 7, dimension D1 for belt seats; 20 in for a toddler's full bucket";
    "play.swing.seats" "Play" "Seat to the next seat, at least 24 in" 0.61 "m" false Checked "CPSC 325, table 7, dimension D2; 20 in for toddlers";
    "play.swing.ground" "Play" "Seat at rest at least 12 in above the surface" 0.305 "m" false Checked "CPSC 325, table 7, dimension D3, which gives 12 in for belt seats and 24 in for a toddler's full bucket";
    "play.swing.side" "Play" "Clear at the side of each seat, at least 20 in" 0.508 "m" false Checked "CPSC 325, table 7, dimension D4";
    "play.swing.bay" "Play" "At most two to-fro swings in one bay of the frame" 2.0 "seats" true Checked "CPSC 325, 5.3.8.3.1";
    "play.swing.pivot" "Play" "Pivot of a full bucket swing between 47 and 96 in above the surface" 2.438 "m" true Checked "CPSC 325, 5.3.8.3.2";
    "play.swing.pull" "Play" "The frame and its footing hold the pull of every seat at the bottom of its swing" 1.0 "ratio" true Convention "Ours: the pull is (3 - 2 cos a) times the weight at the bottom of a swing let go from the angle a, taken as a 60 kg child at 60 degrees. The sections are then sized by the same timber and steel figures that bones.rs uses, and the footing by its own weight against overturning. EN 1176-1 gives the real loading cases and was not read";
    "play.slide.slope" "Play" "Average incline of a slide chute at most 30 degrees" 0.577 "slope" true Checked "CPSC 325, 5.3.6.3.4: the height to horizontal length ratio shown in figure 20 does not exceed 0.577; 0.445, that is 24 degrees, for toddlers";
    "play.slide.part" "Play" "No part of a chute steeper than 50 degrees" 50.0 "degrees" true Checked "CPSC 325, 5.3.6.3.4; 30 degrees for toddlers";
    "play.slide.exit" "Play" "Exit region of a chute at least 11 in long, and between 0 and minus 4 degrees" 0.279 "m" false Checked "CPSC 325, 5.3.6.4; 7 to 10 in for toddlers";
    "play.slide.lip" "Play" "Exit at most 11 in above the surface where the slide is no more than 4 ft high, and 7 to 15 in where it is higher" 0.381 "m" true Checked "CPSC 325, 5.3.6.4";
    "play.slide.side" "Play" "Sides of an open chute at least 4 in high along the whole of the sliding surface" 0.102 "m" false Checked "CPSC 325, 5.3.6.3.4";
    "play.slide.tube" "Play" "Inside of a tube slide at least 23 in across" 0.584 "m" false Checked "CPSC 325, 5.3.6.3.5";
    "play.slide.speed" "Play" "Speed at the end of a slide" 5.2 "m/s" true Convention "Ours. The bed is walked down step by step with a friction of 0.22 between a child and a plastic chute. The bound is the speed that walk gives for a chute 2 m high at the handbook's steepest average of 30 degrees, which is what a platform may stand at without an intermediate standing surface. No authority was read: the handbook shapes the exit region instead of limiting the speed";
    "play.slide.deep" "Play" "Platform at the head of a slide at least 14 in deep" 0.356 "m" false Checked "CPSC 325, 5.3.6.2; 19 in for toddlers";
    "play.guard" "Play" "Guard at least 38 in above a platform whose fall is over 30 in, and a closed barrier where it is over 48 in" 0.965 "m" false Checked "CPSC 325, table 4, school-age column; the preschool column gives 29 in, over 20 in and over 30 in";
    "play.guard.gap" "Play" "Bottom of a guard between 9 and 28 in above the platform; a barrier closes below 3.5 in" 0.711 "m" true Checked "CPSC 325, table 4";
    "play.trap.head" "Play" "No opening that a head can enter: between 3.5 and 9 in across" 1.0 "ratio" false Checked "CPSC 325, 3.3.1 and appendix B.2.4: spaces greater than 3.5 inches and less than 9 inches";
    "play.trap.angle" "Play" "Angles between two parts greater than 55 degrees, unless the lower leg is level or below it" 55.0 "degrees" false Checked "CPSC 325, 3.3.2 and figure 5";
    "play.hang" "Play" "Nothing hangs within 45 degrees of level below 7 ft over the surface" 2.134 "m" false Checked "CPSC 325, 3.5; swings, climbing nets and anything over 7 ft that is an inch thick are excepted";
    "play.fall" "Play" "Fall height within what the surface under it is rated for" 1.0 "ratio" true Checked "CPSC 325, table 2: 9 in of sand holds a fall of 4 ft, pea gravel 5 ft, wood mulch 7 ft and wood chips 10 ft, and 6 in of shredded rubber 10 ft. The rating of a poured rubber mat and of grass over a mat is ours, after what makers publish; ASTM F1292 and EN 1177 give the real test and were not read";
    "play.fall.max" "Play" "Free height of fall at most 3 m" 3.0 "m" true Convention "Said in several places to be the limit of EN 1176-1, which was not read. The American handbook sets no single maximum, and its surfacing table stops at 10 ft, which is 3.05 m";
    "play.soft.depth" "Play" "Loose fill at least 9 in deep, shredded rubber 6 in" 0.229 "m" false Checked "CPSC 325, 2.4.2.2 item 7: never use less than 9 inches of loose-fill material except for shredded or recycled rubber, where 6 inches is recommended";
    "play.grip" "Play" "Rungs and rails between 0.95 and 1.55 in across" 0.0241 "m" false Checked "CPSC 325, 5.2.2; 0.60 to 1.20 in for toddlers, and 1.25 in preferred";
    "play.rest" "Play" "A place to stand and think on the way up above 6 ft" 1.829 "m" true Checked "CPSC 325, 5.2: access to platforms over 6 feet high, free-standing slides apart, should provide an intermediate standing surface";
    "play.step" "Play" "Stepped platforms rise at most 18 in without a rung between them" 0.457 "m" true Checked "CPSC 325, 5.1.2; 12 in for preschool and 7 in for toddlers";
    "play.spin" "Play" "Peripheral speed of a carousel at most 13 ft a second" 3.962 "m/s" true Checked "CPSC 325, 5.3.3: a means should be provided to limit the peripheral speed of rotation to a maximum of 13 ft/sec";
    "play.seesaw" "Play" "A seesaw rises at most 25 degrees from level" 25.0 "degrees" true Checked "CPSC 325, 5.3.5.1: the maximum attainable angle between a line connecting the seats and the horizontal is 25 degrees";
    "play.rocker" "Play" "Seat of a spring rocker 14 to 28 in above the ground" 0.711 "m" true Checked "CPSC 325, 5.3.7; 12 to 16 in for toddlers, and 37 in between the centres of opposing seats";
    "play.route" "Play" "A route through a play area at least 60 in wide, narrowing to 36 in over short lengths" 1.525 "m" false Checked "ADA 2010 standards 1008.2.4, as set out in the US Access Board guide to chapter 10, play areas, read at access-board.gov";
    "play.route.slope" "Play" "A ground route in a play area no steeper than 1 in 16" 0.0625 "ratio" true Checked "US Access Board guide to chapter 10, play areas, read at access-board.gov";
    "play.transfer" "Play" "Transfer platform 11 to 18 in above the surface, and at least 24 by 14 in" 0.457 "m" true Checked "ADA 2010 standards 1008.3, as set out in the US Access Board guide to chapter 10";
    "play.ground.kinds" "Play" "One of each kind of ground level item on the accessible route, and as many again as the table asks for" 1.0 "ratio" false Checked "ADA 2010 standards 240.2.1.1 and the table of 240.2.1.2, as set out in the US Access Board guide to chapter 10";
    "play.watch" "Play" "A seat for the grown-ups within 20 m of every item, looking at it" 20.0 "m" true Convention "Ours; no authority found. The handbook asks only that a blockade round a swing area does not hamper supervision by blocking visibility (5.3.8.1)";
    "play.gate" "Play" "A playground by a road is fenced, and its gate does not open onto the carriageway" 1.0 "ratio" false Convention "Ours, after ASTM F2049, a guide for fences and barriers round outdoor play areas, which was not read; the handbook speaks only of a low blockade round a swing area";
    "play.zip.brake" "Play" "A zip line reaches its brake below 5 m a second and stops within the braking length" 5.0 "m/s" true Convention "Ours; no authority was read. EN 1176-4 covers cableways and was not read";
    "play.ride.g" "Play" "Sustained acceleration on a ride at most 6 g, seat to head" 6.0 "g" true Convention "A British report found by search says that BS EN 13814 takes an upper limit of about 6 g for seat to head acceleration. Neither EN 13814 nor ASTM F2291 was read, and their real envelopes depend on the direction of the push and how long it lasts";
    "play.ride.side" "Play" "Sideways acceleration on a ride at most 1.8 g" 1.8 "g" true Convention "Ours; ASTM F2291 and EN 13814 give the real limits and were not read";
    "play.ride.brake" "Play" "Normal braking at most 0.5 g, and an emergency stop at most 0.7 g" 0.7 "g" true Convention "DIN EN 13814:2005 is quoted as giving 0.7 g for an emergency and 0.5 g for a normal stop on rail-guided rides. That edition is superseded and was not read";
    "play.park.bay" "Play" "Car bay 2.5 by 5.0 m, with an aisle of 6.0 m between the rows" 2.5 "m" false Convention "Common practice; no authority was read. The accessible bays follow the rule below";
    "play.slide.fast" "Play" "A long slide with brake sections stays under 12 m a second" 12.0 "m/s" true Convention "Ours; no authority was read. The bed is walked down with a friction of 0.22 and brake sections, nearly level, are lengthened until the speed holds. Twelve metres a second is about what a long dry slide reaches before a rider loses control of their posture";
    "play.slide.brake" "Play" "A brake section pulls a rider down at no more than half a g" 0.5 "g" true Convention "Ours, taken from the same figure as a normal braking of a ride. No authority for slides was read";
    "play.queue" "Play" "A queue lane at least 1.0 m wide between its rails" 1.0 "m" false Convention "Ours; no authority was read. A lane narrower than this cannot be left by somebody who is unwell";
    "play.ride.clear" "Play" "At least 0.5 m clear round a moving car, and 2.0 m where a rider can reach out" 0.5 "m" false Convention "Ours, after the idea of a clearance envelope in EN 13814, which was not read. The real figures depend on whether the rider is held in and on the speed";
    "play.aid" "Play" "First aid within 200 m of every ride" 200.0 "m" true Convention "Ours; no authority was read";
    "play.service" "Play" "A service road at least 3.5 m wide reaches every ride" 3.5 "m" false Convention "Ours; no authority was read. A fire service road is usually asked to be wider";
    "play.park.walk" "Play" "No more than 180 m from the furthest car bay to the entrance" 180.0 "m" true Convention "Ours; no authority was read";
    "play.park.ada" "Play" "Accessible car bays by the table: one for the first 25, and 2 percent of a car park over 500" 1.0 "ratio" false Checked "ADA 2010 standards 208.2 and its table; 502.2 gives a car space 96 in wide and a van space 132 in, 502.3 an access aisle 60 in wide, and 208.2.4 one van space in every six";
    "play.swing.sweep" "Play" "A rider passes every part of the structure by at least 400 mm, through the whole of the arc" 0.4 "m" false Convention "Ours. The handbook sets the clearances round a seat in table 7 and keeps the frame out of the use zone (5.3.8.3.3), but it does not measure the arc itself, because it never imagines a frame shaped like these. The arc is walked in thirteen steps with a body taken 1.2 m above the seat, and 400 mm is taken from the 30 in that table 7 wants at the side of a seat, less the thickness of a limb. EN 1176-2 gives the real clearance envelope and was not read";
    "play.swing.foot" "Play" "Each footing holds the uplift at its leg by its own weight" 1.0 "ratio" true Convention "Ours. A square concrete block 700 mm deep at 24 kN per m3 is widened until its weight exceeds the uplift, which is taken as the pull of every seat at the bottom of its travel shared over the legs, with a third more for the lightest leg. The ground over the block is taken as holding nothing. EN 1176-1 gives the real anchorage cases and was not read";
}

pub fn rule(id: &str) -> &'static Rule {
    for r in RULES.iter() {
        if r.id == id {
            return r;
        }
    }
    &RULES[0]
}

/// Used by the document that `vitruvian rules` prints.
pub fn code_edition() -> String {
    format!("{}{}", IBC, S)
}

/// Equal risers no higher than `most`: their number and height.
pub fn risers(rise: f64, most: f64) -> (usize, f64) {
    let mut n = crate::math::ceil(rise / most - 1e-9) as usize;
    if n < 1 {
        n = 1;
    }
    (n, rise / n as f64)
}
