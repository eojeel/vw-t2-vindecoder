use laravel::prelude::*;

use crate::http::handlers::vins;

pub fn routes(route: &mut Router) {
    route.get("/", vins::create);
    route.post("/vins", vins::store);
    route.get("/vins", vins::index);
    route.get("/vin/{chassis_number}", vins::show);

    route.fallback(async || laravel::abort(404));
}
