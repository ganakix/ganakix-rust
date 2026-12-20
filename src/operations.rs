// GENERATED from the Ganakix OpenAPI file, openapi.public.v1.json
// (API 0.6.0, spec fe6c875212091c5b). Do not edit by hand: it is regenerated when the API changes.

use serde_json::Value;

use crate::{Client, Error, Transport};

/// Every route of the API, one method each.
impl<T: Transport + Sync> Client<T> {
    /// `POST /ascendant`, scope `charts:read`.
    pub async fn ascendant(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ascendant", &[], &[], Some(body), None).await
    }

    /// `POST /ashtakavarga`, scope `strength:read`.
    pub async fn ashtakavarga(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ashtakavarga", &[], &[], Some(body), None).await
    }

    /// `POST /ashtakavarga-prastara`, scope `strength:read`.
    pub async fn ashtakavarga_prastara(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ashtakavarga-prastara", &[], &[], Some(body), None).await
    }

    /// The year that begins at the Lichun of `lichun_year`, its pillar and the twelve animals' rows; `animal` keeps that animal's row only. `POST /bazi/animal-year`, scope `bazi:read`.
    pub async fn bazi_animal_year(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/animal-year", &[], &[], Some(body), None).await
    }

    /// The pillars, stems and branches, the day master, element counts, relations and luck pillars, read on the birth's local clock in true solar time. `POST /bazi/chart`, scope `bazi:read`.
    pub async fn bazi_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/chart", &[], &[], Some(body), None).await
    }

    /// The day's pillar, its hours with the noble helper's marked, and tomorrow's day pillar with the chart's pillars it clashes with. `POST /bazi/day`, scope `bazi:read`.
    pub async fn bazi_day(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/day", &[], &[], Some(body), None).await
    }

    /// The lunar New Year that falls in the civil `year`, and each lunar month that holds a day of it: its lunar year's stem and branch, its number, whether it is a leap month, its first day (China Standard Time) and its length in days. `POST /bazi/lunar-calendar`, scope `bazi:read`.
    pub async fn bazi_lunar_calendar(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/lunar-calendar", &[], &[], Some(body), None).await
    }

    /// Each side's day master and the relations between the two charts' pillars. `POST /bazi/match`, scope `bazi:read`.
    pub async fn bazi_match(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/match", &[], &[], Some(body), None).await
    }

    /// The month pillars of the Chinese year that holds `at`, each with its relations to the chart. `POST /bazi/months`, scope `bazi:read`.
    pub async fn bazi_months(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/months", &[], &[], Some(body), None).await
    }

    /// The year, month, day and hour pillars of the moment `at` (default the moment of the request), with their relations to the chart. `POST /bazi/now`, scope `bazi:read`.
    pub async fn bazi_now(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/now", &[], &[], Some(body), None).await
    }

    /// The 24 terms whose instant falls in the civil `year` on the clock of `timezone`, in time order. `POST /bazi/solar-terms`, scope `bazi:read`.
    pub async fn bazi_solar_terms(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/solar-terms", &[], &[], Some(body), None).await
    }

    /// The Chinese year that holds `at` and its pillar's relations to the chart's pillars. `POST /bazi/year`, scope `bazi:read`.
    pub async fn bazi_year(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bazi/year", &[], &[], Some(body), None).await
    }

    /// Each house's strength in virupas and rupas, by its method; `notes` are codes. `POST /bhava-bala`, scope `strength:read`.
    pub async fn bhava_bala(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bhava-bala", &[], &[], Some(body), None).await
    }

    /// The twelve bhavas by Sripati's midpoints, each with its sign and the grahas it holds. `POST /bhava-chalit`, scope `charts:read`.
    pub async fn bhava_chalit(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bhava-chalit", &[], &[], Some(body), None).await
    }

    /// Each house's span, its sign and occupants, and the grahas that sit in another house by the Chalit. `POST /bhava-spans`, scope `charts:read`.
    pub async fn bhava_spans(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/bhava-spans", &[], &[], Some(body), None).await
    }

    /// `POST /birth-chart`, scope `charts:read`.
    pub async fn birth_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/birth-chart", &[], &[], Some(body), None).await
    }

    /// The routes of this version with their methods and credit prices. `GET /catalog`, scope `meta:read`.
    pub async fn catalog(&self) -> Result<Value, Error> {
        self.call("GET", "/catalog", &[], &[], None, None).await
    }

    /// For each sign, its Argala lines and whether a reverse Argala applies; and the Pachakadi roles, by their ids. `POST /chart-overlays`, scope `charts:read`.
    pub async fn chart_overlays(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/chart-overlays", &[], &[], Some(body), None).await
    }

    /// The eight kootas of two births, each with its score and the total out of 36, read from both Moons. `POST /compatibility`, scope `compatibility:read`.
    pub async fn compatibility(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/compatibility", &[], &[], Some(body), None).await
    }

    /// `POST /dasha`, scope `dasha:read`.
    pub async fn dasha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/dasha", &[], &[], Some(body), None).await
    }

    /// The Mahadashas of the dasha named by `system`, from birth: lord or sign, years, start and end; `applies` is false where the system's own condition is not met. `POST /dasha-system`, scope `dasha:read`.
    pub async fn dasha_system(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/dasha-system", &[], &[], Some(body), None).await
    }

    /// Each day from `from` for `days` days at the place, read for each birth. `POST /day-range`, scope `panchanga:read`.
    pub async fn day_range(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/day-range", &[], &[], Some(body), None).await
    }

    /// Each period of `date` (today without one) at the place, with its start and end on the place's clock. `POST /day-timings`, scope `panchanga:read`.
    pub async fn day_timings(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/day-timings", &[], &[], Some(body), None).await
    }

    /// The moments in `days` days from `from` when `graha` reaches `degree`, on the reader's clock. `POST /degree-search`, scope `transit:read`.
    pub async fn degree_search(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/degree-search", &[], &[], Some(body), None).await
    }

    /// `POST /divisional-chart`, scope `charts:read`.
    pub async fn divisional_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/divisional-chart", &[], &[], Some(body), None).await
    }

    /// The next or previous eclipse, or every eclipse within a window, with its type, its greatest instant and its magnitudes. `POST /eclipses`, scope `panchanga:read`.
    pub async fn eclipses(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/eclipses", &[], &[], Some(body), None).await
    }

    /// Store one rating of a route, with optional text, for the key's account. `POST /feedback`, scope `meta:read`.
    pub async fn feedback(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/feedback", &[], &[], Some(body), None).await
    }

    /// The Lagna and the nine grahas in each of the finer vargas, by sign. `POST /fine-vargas`, scope `charts:read`.
    pub async fn fine_vargas(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/fine-vargas", &[], &[], Some(body), None).await
    }

    /// The Ghatak table row for the natal Moon sign, and the favourable signs with their lords and days. `POST /ghatak-favorable`, scope `charts:read`.
    pub async fn ghatak_favorable(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ghatak-favorable", &[], &[], Some(body), None).await
    }

    /// Each requested Lot's longitude and sign under the ruleset, reversed by sect where the ruleset says so. `POST /hellenistic/lots/calculate`, scope `hellenistic:read`.
    pub async fn hellenistic_lots_calculate(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/lots/calculate", &[], &[], Some(body), None).await
    }

    /// The profected sign and its lord, the lord of the year, for the year of life the target instant falls in. `POST /hellenistic/profections/annual`, scope `hellenistic:read`.
    pub async fn hellenistic_profections_annual(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/profections/annual", &[], &[], Some(body), None).await
    }

    /// One profected sign and lord of the year per year of life, from `start_age` to `end_age`. `POST /hellenistic/profections/timeline`, scope `hellenistic:read`.
    pub async fn hellenistic_profections_timeline(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/profections/timeline", &[], &[], Some(body), None).await
    }

    /// Sect, lots, the annual profection and zodiacal releasing at `at` (each technique on request), on the whole-sign chart. `POST /hellenistic/reading`, scope `hellenistic:read`.
    pub async fn hellenistic_reading(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/reading", &[], &[], Some(body), None).await
    }

    /// The birth's and the partner's whole-sign charts, sect and lots, side by side. `POST /hellenistic/relationship`, scope `hellenistic:read`.
    pub async fn hellenistic_relationship(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/relationship", &[], &[], Some(body), None).await
    }

    /// Each ruleset id the Hellenistic routes take, shipped, reserved or rejected. `GET /hellenistic/rulesets`, scope `hellenistic:read`.
    pub async fn hellenistic_rulesets(&self) -> Result<Value, Error> {
        self.call("GET", "/hellenistic/rulesets", &[], &[], None, None).await
    }

    /// The chart's sect and the sect light. `POST /hellenistic/sect`, scope `hellenistic:read`.
    pub async fn hellenistic_sect(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/sect", &[], &[], Some(body), None).await
    }

    /// The period at each level, down to `through_level`, that the target instant falls in, released from the Lot asked. `POST /hellenistic/zodiacal-releasing/active`, scope `hellenistic:read`.
    pub async fn hellenistic_zodiacal_releasing_active(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/zodiacal-releasing/active", &[], &[], Some(body), None).await
    }

    /// The periods down to `through_level` from `start_days` to `end_days` after birth, released from the Lot asked, at most `max_periods` of them. `POST /hellenistic/zodiacal-releasing/timeline`, scope `hellenistic:read`.
    pub async fn hellenistic_zodiacal_releasing_timeline(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/zodiacal-releasing/timeline", &[], &[], Some(body), None).await
    }

    /// The KP horary (prashna) chart for a number from the querent, cast for the moment and place asked. `POST /horary`, scope `kp:read`.
    pub async fn horary(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/horary", &[], &[], Some(body), None).await
    }

    /// `POST /houses`, scope `charts:read`.
    pub async fn houses(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/houses", &[], &[], Some(body), None).await
    }

    /// The Indu Lagna's sign and lord, with the Lagna's and the Moon's signs and the ninth signs it is counted from. `POST /indu-lagna`, scope `charts:read`.
    pub async fn indu_lagna(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/indu-lagna", &[], &[], Some(body), None).await
    }

    /// The Karakamsha and the twelfth from it, and the graha the Ishta devata is read from, by their ids. `POST /ishta-devata`, scope `jaimini:read`.
    pub async fn ishta_devata(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ishta-devata", &[], &[], Some(body), None).await
    }

    /// Each graha's Ishta and Kashta phala in virupas, from its exaltation and Chesta rays. `POST /ishta-kashta`, scope `strength:read`.
    pub async fn ishta_kashta(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ishta-kashta", &[], &[], Some(body), None).await
    }

    /// The Varnada Lagna, each graha's pada and the Pranapada; the Pranapada is null when `birth_time_exact` is false. `POST /jaimini-points`, scope `jaimini:read`.
    pub async fn jaimini_points(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/jaimini-points", &[], &[], Some(body), None).await
    }

    /// `present`, the rule it was read by, the direction, and Rahu's and Ketu's signs. `POST /kaal-sarp`, scope `yoga:read`.
    pub async fn kaal_sarp(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kaal-sarp", &[], &[], Some(body), None).await
    }

    /// The chakra's places and the grahas in each on `date`, against the birth chart. `POST /kalanala`, scope `charts:read`.
    pub async fn kalanala(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kalanala", &[], &[], Some(body), None).await
    }

    /// The Krishnamurti Paddhati chart of a birth: the cusps and planets with their star and sub lords. `POST /kp`, scope `kp:read`.
    pub async fn kp(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp", &[], &[], Some(body), None).await
    }

    /// The KP Vimshottari periods of a birth, from the Moon's position in the KP frame. `POST /kp-dasha`, scope `kp:read`.
    pub async fn kp_dasha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp-dasha", &[], &[], Some(body), None).await
    }

    /// The ruling planets at the moment (now without one), by their ids. `POST /kp-moment`, scope `kp:read`.
    pub async fn kp_moment(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp-moment", &[], &[], Some(body), None).await
    }

    /// The houses Rahu and Ketu signify by KP rules: their own placement, their star lord, their sign lord and the planets they conjoin or are aspected by. `POST /kp-node-signification`, scope `kp:read`.
    pub async fn kp_node_signification(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp-node-signification", &[], &[], Some(body), None).await
    }

    /// For each sidereal longitude, its sign lord, star lord, sub lord and sub-sub lord. `POST /kp-position`, scope `kp:read`.
    pub async fn kp_position(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp-position", &[], &[], Some(body), None).await
    }

    /// Each requested body's sidereal longitude at one instant with its KP sign, star, sub and sub-sub lords. `POST /kp-transit`, scope `kp:read`.
    pub async fn kp_transit(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/kp-transit", &[], &[], Some(body), None).await
    }

    /// The Lal Kitab chart (houses and planets). `POST /lalkitab/chart`, scope `lalkitab:read`.
    pub async fn lalkitab_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/lalkitab/chart", &[], &[], Some(body), None).await
    }

    /// A Lal Kitab chart from each of the nine planets placed by house. `POST /lalkitab/chart-by-houses`, scope `lalkitab:read`.
    pub async fn lalkitab_chart_by_houses(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/lalkitab/chart-by-houses", &[], &[], Some(body), None).await
    }

    /// The Lal Kitab year chart (varshphal) for the year of life running on `at` (35-year cycle; Saturn at year 1). `POST /lalkitab/varshphal`, scope `lalkitab:read`.
    pub async fn lalkitab_varshphal(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/lalkitab/varshphal", &[], &[], Some(body), None).await
    }

    /// Place suggestions as the user types, proxied to the private Location service. `GET /location/autocomplete`, scope `location:read`.
    pub async fn location_autocomplete(&self, q: &str, limit: Option<&str>, country: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/location/autocomplete", &[], &[("q", Some(q)), ("limit", limit), ("country", country)], None, None).await
    }

    /// The place an earlier answer's `id` names (`geonames:<digits>`, or the bare digits), proxied to the private Location service. `GET /location/places`, scope `location:read`.
    pub async fn location_places(&self, place_id: &str) -> Result<Value, Error> {
        self.call("GET", "/location/places", &[], &[("place_id", Some(place_id))], None, None).await
    }

    /// Coordinate to the nearest settlements, proxied to the private Location service; `distanceMeters` is to each settlement's centre, not to a street address. `GET /location/reverse`, scope `location:read`.
    pub async fn location_reverse(&self, latitude: &str, longitude: &str, limit: Option<&str>, radius_m: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/location/reverse", &[], &[("latitude", Some(latitude)), ("longitude", Some(longitude)), ("limit", limit), ("radius_m", radius_m)], None, None).await
    }

    /// Forward place search, proxied to the private Location service. `GET /location/search`, scope `location:read`.
    pub async fn location_search(&self, q: &str, limit: Option<&str>, country: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/location/search", &[], &[("q", Some(q)), ("limit", limit), ("country", country)], None, None).await
    }

    /// Coordinate to IANA zone, proxied to the private Location service. `GET /location/timezone`, scope `location:read`.
    pub async fn location_timezone(&self, latitude: &str, longitude: &str) -> Result<Value, Error> {
        self.call("GET", "/location/timezone", &[], &[("latitude", Some(latitude)), ("longitude", Some(longitude))], None, None).await
    }

    /// Each pair of grahas' relation, by their ids. `POST /maitri-table`, scope `charts:read`.
    pub async fn maitri_table(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/maitri-table", &[], &[], Some(body), None).await
    }

    /// Whether Mars forms Mangal dosha in one chart, and the cancellation rules the chosen profile applies. `POST /manglik`, scope `compatibility:read`.
    pub async fn manglik(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/manglik", &[], &[], Some(body), None).await
    }

    /// `POST /moon-phases`, scope `panchanga:read`.
    pub async fn moon_phases(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/moon-phases", &[], &[], Some(body), None).await
    }

    /// The Koota facts that two Moon signs alone give. `POST /moon-sign-matching`, scope `compatibility:read`.
    pub async fn moon_sign_matching(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/moon-sign-matching", &[], &[], Some(body), None).await
    }

    /// Rahu kalam, yamaganda, gulika kalam, abhijit, brahma, vijaya and nishita kala for the civil day of the instant at the place. `POST /muhurta`, scope `muhurta:read`.
    pub async fn muhurta(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/muhurta", &[], &[], Some(body), None).await
    }

    /// The dates in the next `days` days on which `act` is classically allowed at the place. `POST /muhurta-act-dates`, scope `muhurta:read`.
    pub async fn muhurta_act_dates(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/muhurta-act-dates", &[], &[], Some(body), None).await
    }

    /// The dates and windows for `activity` from `from`, checked against the people the occasion names (bride and groom, householder, traveller or child). `POST /muhurta-dates`, scope `muhurta:read`.
    pub async fn muhurta_dates(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/muhurta-dates", &[], &[], Some(body), None).await
    }

    /// Each occurrence of the named muhurta from the instant onward, within the window, at the place. `POST /muhurta-search`, scope `muhurta:read`.
    pub async fn muhurta_search(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/muhurta-search", &[], &[], Some(body), None).await
    }

    /// The chart's grahas by nakshatra, by their ids. `POST /nakshatra-matrix`, scope `charts:read`.
    pub async fn nakshatra_matrix(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/nakshatra-matrix", &[], &[], Some(body), None).await
    }

    /// The Koota facts that the nakshatra padas of two names' first sounds give. `POST /name-matching`, scope `compatibility:read`.
    pub async fn name_matching(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/name-matching", &[], &[], Some(body), None).await
    }

    /// Exactly one of: the one sound it opens with, the sounds the table leaves open, or none. `POST /name-read`, scope `compatibility:read`.
    pub async fn name_read(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/name-read", &[], &[], Some(body), None).await
    }

    /// The name sounds of the avakahada table, each with its nakshatra pada and sign. `POST /name-sounds`, scope `compatibility:read`.
    pub async fn name_sounds(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/name-sounds", &[], &[], Some(body), None).await
    }

    /// The nine taras counted from the Moon's nakshatra, with the nakshatras in each, by their ids. `POST /navatara`, scope `charts:read`.
    pub async fn navatara(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/navatara", &[], &[], Some(body), None).await
    }

    /// From `from` (today without one): the coming phases and the next eclipse visible at the place. `POST /next-sky-events`, scope `panchanga:read`.
    pub async fn next_sky_events(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/next-sky-events", &[], &[], Some(body), None).await
    }

    /// Numerology compatibility facts of two people. `POST /numerology/compatibility`, scope `numerology:read`.
    pub async fn numerology_compatibility(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/compatibility", &[], &[], Some(body), None).await
    }

    /// Core numbers (Chaldean by default, or Pythagorean). `POST /numerology/core`, scope `numerology:read`.
    pub async fn numerology_core(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/core", &[], &[], Some(body), None).await
    }

    /// Personal year, month and day cycles. `POST /numerology/cycles`, scope `numerology:read`.
    pub async fn numerology_cycles(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/cycles", &[], &[], Some(body), None).await
    }

    /// The number of a mobile, vehicle or house number. `POST /numerology/everyday`, scope `numerology:read`.
    pub async fn numerology_everyday(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/everyday", &[], &[], Some(body), None).await
    }

    /// Numbers of other spellings of a name. `POST /numerology/spellings`, scope `numerology:read`.
    pub async fn numerology_spellings(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/spellings", &[], &[], Some(body), None).await
    }

    /// One further topic's numbers, by id: birth_chart (Chaldean); life_stages, essence, name_in_depth or karmic_numbers (Pythagorean). `POST /numerology/topic`, scope `numerology:read`.
    pub async fn numerology_topic(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/numerology/topic", &[], &[], Some(body), None).await
    }

    /// Each check's convention, whether it is present and, for the Pitra dosha, its level. `POST /other-afflictions`, scope `yoga:read`.
    pub async fn other_afflictions(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/other-afflictions", &[], &[], Some(body), None).await
    }

    /// Tithi, vara, nakshatra, yoga and karana at one UTC instant. `POST /panchanga`, scope `panchanga:read`.
    pub async fn panchanga(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/panchanga", &[], &[], Some(body), None).await
    }

    /// The current tithi, vara, nakshatra, yoga and karana at the instant, and each change of them within the window, at the place. `POST /panchanga-transitions`, scope `panchanga:read`.
    pub async fn panchanga_transitions(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/panchanga-transitions", &[], &[], Some(body), None).await
    }

    /// The sign ingresses, retrograde and direct stations and conjunctions of one body within the window after the instant. `POST /planetary-events`, scope `transit:read`.
    pub async fn planetary_events(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/planetary-events", &[], &[], Some(body), None).await
    }

    /// Sidereal (True Lahiri) ecliptic longitudes at one UTC instant, for the requested bodies or a default nine. `POST /planetary-positions`, scope `charts:read`.
    pub async fn planetary_positions(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/planetary-positions", &[], &[], Some(body), None).await
    }

    /// The chart cast at `asked_at` at the place, and for the question's kind each verse's conditions, formed or not; never added up into a verdict. `POST /prashna`, scope `charts:read`.
    pub async fn prashna(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/prashna", &[], &[], Some(body), None).await
    }

    /// The day in each regional calendar at the moment (now without one). `POST /regional-calendars`, scope `panchanga:read`.
    pub async fn regional_calendars(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/regional-calendars", &[], &[], Some(body), None).await
    }

    /// The next occurrence of each requested event kind after the instant, at the place, within the search window; an event that does not occur in the window says why. `POST /rise-set`, scope `panchanga:read`.
    pub async fn rise_set(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/rise-set", &[], &[], Some(body), None).await
    }

    /// Whether Saturn, at the instant asked, is in sade sati from the natal Moon: the phase, the natal Moon sign and Saturn's house from the Moon. `POST /sade-sati`, scope `transit:read`.
    pub async fn sade_sati(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/sade-sati", &[], &[], Some(body), None).await
    }

    /// The Sarvatobhadra chakra rulesets. `GET /sarvatobhadra/rulesets`, scope `sarvatobhadra:read`.
    pub async fn sarvatobhadra_rulesets(&self) -> Result<Value, Error> {
        self.call("GET", "/sarvatobhadra/rulesets", &[], &[], None, None).await
    }

    /// Saturn's house from the natal Moon at the instant asked, and whether that is ashtama, kantaka or ardhashtama shani. `POST /saturn-transits`, scope `transit:read`.
    pub async fn saturn_transits(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/saturn-transits", &[], &[], Some(body), None).await
    }

    /// `POST /shadbala`, scope `strength:read`.
    pub async fn shadbala(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/shadbala", &[], &[], Some(body), None).await
    }

    /// The Sun's sidereal sign as the solar month, the sankrantis within the window, the ayana and the ritu. `POST /solar-calendar`, scope `panchanga:read`.
    pub async fn solar_calendar(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/solar-calendar", &[], &[], Some(body), None).await
    }

    /// The calling key's prefix, plan, daily and monthly quotas, per-minute rate and burst. `GET /status`, scope `meta:read`.
    pub async fn status(&self) -> Result<Value, Error> {
        self.call("GET", "/status", &[], &[], None, None).await
    }

    /// The running Tajika month and day: each with its starts and ends on the birthplace's clock. `POST /tajika-month-day`, scope `charts:read`.
    pub async fn tajika_month_day(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tajika-month-day", &[], &[], Some(body), None).await
    }

    /// The cards of a birth date, by name. `POST /tarot/birth-cards`, scope `tarot:read`.
    pub async fn tarot_birth_cards(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tarot/birth-cards", &[], &[], Some(body), None).await
    }

    /// The 78 cards: ids and names. `GET /tarot/cards`, scope `tarot:read`.
    pub async fn tarot_cards(&self, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/cards", &[], &[("lang", lang)], None, None).await
    }

    /// One card: its id and name. `GET /tarot/cards/{card_id}`, scope `tarot:read`.
    pub async fn tarot_cards_card_id(&self, card_id: &str, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/cards/{card_id}", &[("card_id", card_id)], &[("lang", lang)], None, None).await
    }

    /// One card for a date (today, UTC, when none is sent), fixed by the date and, when sent, the developer's seed: the same date and seed give the same card to anyone. `POST /tarot/daily`, scope `tarot:read`.
    pub async fn tarot_daily(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tarot/daily", &[], &[], Some(body), None).await
    }

    /// A spread drawn at random: each position's card id and name, and whether it lies reversed. `POST /tarot/draw`, scope `tarot:read`.
    pub async fn tarot_draw(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tarot/draw", &[], &[], Some(body), None).await
    }

    /// count cards dealt from the 78 in order, each with whether it lies reversed. `POST /tarot/shuffle`, scope `tarot:read`.
    pub async fn tarot_shuffle(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tarot/shuffle", &[], &[], Some(body), None).await
    }

    /// The spreads: ids, and positions by number and key. `GET /tarot/spreads`, scope `tarot:read`.
    pub async fn tarot_spreads(&self, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/spreads", &[], &[("lang", lang)], None, None).await
    }

    /// The week's card for each sign, by name. `GET /tarot/week-cards`, scope `tarot:read`.
    pub async fn tarot_week_cards(&self, date: Option<&str>, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/week-cards", &[], &[("date", date), ("lang", lang)], None, None).await
    }

    /// Each of the ten Poruthams for the bride and the groom, from their Moon nakshatras. `POST /ten-poruthams`, scope `compatibility:read`.
    pub async fn ten_poruthams(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/ten-poruthams", &[], &[], Some(body), None).await
    }

    /// The day the thousandth Moon since birth is reached, on the place's clock. `POST /thousand-moons`, scope `panchanga:read`.
    pub async fn thousand_moons(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/thousand-moons", &[], &[], Some(body), None).await
    }

    /// The moment the Sun and Moon return to the birth tithi in `target_year` (the year running now without one), and its chart. `POST /tithi-pravesha`, scope `charts:read`.
    pub async fn tithi_pravesha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tithi-pravesha", &[], &[], Some(body), None).await
    }

    /// The transiting planets at one instant, each with the house it occupies counted from the natal reference (the Moon by default) and its vedha. `POST /transit`, scope `transit:read`.
    pub async fn transit(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/transit", &[], &[], Some(body), None).await
    }

    /// Each change from `start` for `days` days, on the reader's clock, against the birth chart. `POST /transit-calendar`, scope `transit:read`.
    pub async fn transit_calendar(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/transit-calendar", &[], &[], Some(body), None).await
    }

    /// The events of one planet's transit within a window, each with the sign entered, its house from the natal reference and the vedha that obstructs it. `POST /transit-events`, scope `transit:read`.
    pub async fn transit_events(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/transit-events", &[], &[], Some(body), None).await
    }

    /// Gulika's and Mandi's longitudes and signs, and whether the birth is by day. `POST /upagraha`, scope `charts:read`.
    pub async fn upagraha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/upagraha", &[], &[], Some(body), None).await
    }

    /// The solar return of `target_year` (the year running now without one): its chart, Muntha and year lord; `matter_house` asks one life area. `POST /varshaphala`, scope `charts:read`.
    pub async fn varshaphala(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/varshaphala", &[], &[], Some(body), None).await
    }

    /// The Vastu marma rulesets. `GET /vastu/marma/rulesets`, scope `vastu:read`.
    pub async fn vastu_marma_rulesets(&self) -> Result<Value, Error> {
        self.call("GET", "/vastu/marma/rulesets", &[], &[], None, None).await
    }

    /// The Vastu rulesets. `GET /vastu/rulesets`, scope `vastu:read`.
    pub async fn vastu_rulesets(&self) -> Result<Value, Error> {
        self.call("GET", "/vastu/rulesets", &[], &[], None, None).await
    }

    /// Each graha's strength out of 20 in each scheme; `notes` are codes. `POST /vimsopaka`, scope `strength:read`.
    pub async fn vimsopaka(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/vimsopaka", &[], &[], Some(body), None).await
    }

    /// The six special nakshatras from the birth star with the grahas in each at noon on `date`, and the birth grahas in a pushkara degree. `POST /vital-stars`, scope `charts:read`.
    pub async fn vital_stars(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/vital-stars", &[], &[], Some(body), None).await
    }

    /// The midpoint composite chart (Townley) and its aspects. `POST /western/composite`, scope `western:read`.
    pub async fn western_composite(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/composite", &[], &[], Some(body), None).await
    }

    /// The chart of the midpoint in time and place (Davison) and its aspects. `POST /western/davison`, scope `western:read`.
    pub async fn western_davison(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/davison", &[], &[], Some(body), None).await
    }

    /// The Moon, Sun, Mercury, Venus and Mars across the birth chart on one local date. `POST /western/day`, scope `western:read`.
    pub async fn western_day(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/day", &[], &[], Some(body), None).await
    }

    /// The windows in `days` days from `start` that the electional rules mark for the matter. `POST /western/good-days`, scope `western:read`.
    pub async fn western_good_days(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/good-days", &[], &[], Some(body), None).await
    }

    /// The horary chart for the moment and place, with the significators of the topic. `POST /western/horary`, scope `western:read`.
    pub async fn western_horary(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/horary", &[], &[], Some(body), None).await
    }

    /// The return chart of the Moon to its natal longitude after `from`, compared with the birth chart. `POST /western/lunar-return`, scope `western:read`.
    pub async fn western_lunar_return(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/lunar-return", &[], &[], Some(body), None).await
    }

    /// The Moon's phase, sign, void-of-course and next phases at the instant. `POST /western/moon`, scope `western:read`.
    pub async fn western_moon(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/moon", &[], &[], Some(body), None).await
    }

    /// Planets, houses, angles, aspects, dignities and patterns of the birth chart, in the modern or the traditional layer. `POST /western/natal`, scope `western:read`.
    pub async fn western_natal(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/natal", &[], &[], Some(body), None).await
    }

    /// The windows of the span that starts at `start`, across the birth chart. `POST /western/periods`, scope `western:read`.
    pub async fn western_periods(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/periods", &[], &[], Some(body), None).await
    }

    /// The secondary progressed chart (Leo) for `target_date` and its aspects to the birth chart. `POST /western/progressed`, scope `western:read`.
    pub async fn western_progressed(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/progressed", &[], &[], Some(body), None).await
    }

    /// The birth chart, or a solar or lunar return, in the sidereal zodiac (Fagan-Bradley); `chart` picks `natal` (the default), `solar_return` (with `year`) or `lunar_return` (with `from` and `from_timezone`). `POST /western/sidereal`, scope `western:read`.
    pub async fn western_sidereal(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/sidereal", &[], &[], Some(body), None).await
    }

    /// Each sign's element, modality and traditional ruler, and the angle between the two signs (the same sign, sextile, square, trine, opposition or disjunct), in the tropical zodiac. `POST /western/sign-pair`, scope `western:read`.
    pub async fn western_sign_pair(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/sign-pair", &[], &[], Some(body), None).await
    }

    /// The planets' signs and motion at the instant. `POST /western/sky-now`, scope `western:read`.
    pub async fn western_sky_now(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/sky-now", &[], &[], Some(body), None).await
    }

    /// The year from `start`: the eclipses and retrograde periods, placed in the birth chart's houses. `POST /western/sky-year`, scope `western:read`.
    pub async fn western_sky_year(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/sky-year", &[], &[], Some(body), None).await
    }

    /// The return chart (Morin) of the Sun to its natal longitude in `year`, compared with the birth chart. `POST /western/solar-return`, scope `western:read`.
    pub async fn western_solar_return(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/solar-return", &[], &[], Some(body), None).await
    }

    /// The tropical sign the Sun stands in at `datetime_utc`, with the sign's element, modality and traditional ruler, the Sun's longitude, and the exact UTC instants of the Sun's ingress into this sign and into the next one (for a birth on a cusp day). `POST /western/sun-sign`, scope `western:read`.
    pub async fn western_sun_sign(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/sun-sign", &[], &[], Some(body), None).await
    }

    /// Each chart's aspects to the other (Leo's aspects and orbs) and each one's bodies in the other's houses. `POST /western/synastry`, scope `western:read`.
    pub async fn western_synastry(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/synastry", &[], &[], Some(body), None).await
    }

    /// The transit windows of 1 to 400 days from `start` to `end` across the birth chart. `POST /western/transits`, scope `western:read`.
    pub async fn western_transits(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/transits", &[], &[], Some(body), None).await
    }

    /// The yogas the engine evaluates for a birth chart. `POST /yogas`, scope `yoga:read`.
    pub async fn yogas(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/yogas", &[], &[], Some(body), None).await
    }

    /// The eight Yoginis' Mahadashas from birth: Yogini, lord, years, start and end, and the balance at birth. `POST /yogini-dasha`, scope `dasha:read`.
    pub async fn yogini_dasha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/yogini-dasha", &[], &[], Some(body), None).await
    }
}
