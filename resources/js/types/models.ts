export interface Vin {
    id: number;
    chassis_number: string;
    mcode_1: string | null;
    mcode_2: string;
    paint_interior: string;
    model_year: string;
    production_plan: string;
    export_destination: string;
    body_engine_model: string;
}

export interface Color {
    id: number;
    code: string;
    name: string;
    hex_code: string;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    from: number | null;
    to: number | null;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
