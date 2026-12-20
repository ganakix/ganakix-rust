// GENERATED from the Ganakix OpenAPI file, openapi.public.v1.json
// (API 0.5.0, spec 800f3d304920136e). Do not edit by hand: it is regenerated when the API changes.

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

    /// `POST /birth-chart`, scope `charts:read`.
    pub async fn birth_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/birth-chart", &[], &[], Some(body), None).await
    }

    /// `POST /dasha`, scope `dasha:read`.
    pub async fn dasha(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/dasha", &[], &[], Some(body), None).await
    }

    /// `POST /divisional-chart`, scope `charts:read`.
    pub async fn divisional_chart(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/divisional-chart", &[], &[], Some(body), None).await
    }

    /// Sect, lots, the annual profection and zodiacal releasing at `at` (each technique on request), on the whole-sign chart. `POST /hellenistic/reading`, scope `hellenistic:read`.
    pub async fn hellenistic_reading(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/reading", &[], &[], Some(body), None).await
    }

    /// The birth's and the partner's whole-sign charts, sect and lots, side by side. `POST /hellenistic/relationship`, scope `hellenistic:read`.
    pub async fn hellenistic_relationship(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/hellenistic/relationship", &[], &[], Some(body), None).await
    }

    /// `POST /houses`, scope `charts:read`.
    pub async fn houses(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/houses", &[], &[], Some(body), None).await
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

    /// `POST /moon-phases`, scope `panchanga:read`.
    pub async fn moon_phases(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/moon-phases", &[], &[], Some(body), None).await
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

    /// Tithi, vara, nakshatra, yoga and karana at one UTC instant. `POST /panchanga`, scope `panchanga:read`.
    pub async fn panchanga(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/panchanga", &[], &[], Some(body), None).await
    }

    /// Sidereal (True Lahiri) ecliptic longitudes at one UTC instant, for the requested bodies or a default nine. `POST /planetary-positions`, scope `charts:read`.
    pub async fn planetary_positions(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/planetary-positions", &[], &[], Some(body), None).await
    }

    /// `POST /shadbala`, scope `strength:read`.
    pub async fn shadbala(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/shadbala", &[], &[], Some(body), None).await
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

    /// A spread drawn at random: each position's card id and name, and whether it lies reversed. `POST /tarot/draw`, scope `tarot:read`.
    pub async fn tarot_draw(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/tarot/draw", &[], &[], Some(body), None).await
    }

    /// The spreads: ids, and positions by number and key. `GET /tarot/spreads`, scope `tarot:read`.
    pub async fn tarot_spreads(&self, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/spreads", &[], &[("lang", lang)], None, None).await
    }

    /// The week's card for each sign, by name. `GET /tarot/week-cards`, scope `tarot:read`.
    pub async fn tarot_week_cards(&self, date: Option<&str>, lang: Option<&str>) -> Result<Value, Error> {
        self.call("GET", "/tarot/week-cards", &[], &[("date", date), ("lang", lang)], None, None).await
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

    /// Each chart's aspects to the other (Leo's aspects and orbs) and each one's bodies in the other's houses. `POST /western/synastry`, scope `western:read`.
    pub async fn western_synastry(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/synastry", &[], &[], Some(body), None).await
    }

    /// The transit windows of 1 to 400 days from `start` to `end` across the birth chart. `POST /western/transits`, scope `western:read`.
    pub async fn western_transits(&self, body: &Value) -> Result<Value, Error> {
        self.call("POST", "/western/transits", &[], &[], Some(body), None).await
    }
}
