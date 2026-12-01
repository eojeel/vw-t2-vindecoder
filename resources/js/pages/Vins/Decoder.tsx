import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import Bus from '@/components/Bus';
import AppLayout from '@/layouts/AppLayout';
import type { Color, Vin } from '@/types/models';

interface Mcode {
    id: number;
    code: number;
    description: string;
}

interface CodeDetails {
    id: number;
    german_name: string | null;
    english_name: string | null;
}

interface PaintCode extends CodeDetails {
    plate_code: string;
    color_code: string | null;
}

interface InteriorCode extends CodeDetails {
    code: string;
    material: string | null;
}

interface ModelDetails {
    model_description: string;
    engine_spec: string;
    transmission: string;
    engine_code: number | null;
    gearbox_code: number | null;
    extras: number | null;
}

interface DecodedVin {
    model_year: number | null;
    production_date: string;
    mcodes_1: Mcode[];
    mcodes_2: Mcode[];
    paint_codes: PaintCode[];
    interior_codes: InteriorCode[];
    destination: string;
    model_details: ModelDetails | null;
}

interface Props {
    colors: Color[];
    vin?: Vin;
    results?: DecodedVin;
    bus_color?: string | null;
    vin_url?: string;
}

export default function Decoder(props: Props) {
    return (
        <AppLayout>
            <section className="mt-10 mb-10 px-4 text-center">
                <h1 className="container text-center text-2xl/tight font-bold text-vw-navy md:text-3xl/tight lg:text-5xl/none">
                    VW T2 (1970–1979) Vin Decoder
                </h1>
                <p className="mt-2 text-sm tracking-wide text-gray-500">
                    Enter your M-plate data to decode your Volkswagen Type 2
                </p>
            </section>

            <div key={props.vin?.id ?? 'new'} className="container mx-auto flex flex-wrap items-center px-4">
                <BusPreview colors={props.colors} initialColor={props.bus_color ?? ''} vinUrl={props.vin_url} />

                <div className="w-full py-6 md:w-3/5 md:py-0 md:pl-6 lg:w-2/5">
                    <PlateForm vin={props.vin} />

                    {props.results ? <Results results={props.results} /> : <Introduction />}
                </div>
            </div>
        </AppLayout>
    );
}

function BusPreview({ colors, initialColor, vinUrl }: { colors: Color[]; initialColor: string; vinUrl?: string }) {
    const [color, setColor] = useState(initialColor);

    return (
        <div className="@container w-full md:sticky md:top-20 md:w-2/5 md:self-start md:pt-10 lg:w-3/5">
            <Bus color={color} />

            <div className="flex justify-center">
                <select
                    aria-label="Bus colour"
                    value={color}
                    onChange={(event) => setColor(event.target.value)}
                    className="m-1 w-full max-w-xs cursor-pointer rounded-lg border border-vw-silver/60 bg-white px-4 py-2.5 text-sm text-gray-700 shadow-xs transition-colors duration-150 focus:border-vw-blue focus:ring-2 focus:ring-vw-blue/40 focus:outline-hidden"
                >
                    <option value="" disabled hidden>
                        Select a colour
                    </option>
                    {colors.map((option) => (
                        <option key={option.id} value={option.hex_code}>
                            {option.name}
                        </option>
                    ))}
                </select>
            </div>

            {vinUrl && (
                <div className="mt-6 flex justify-center">
                    <div className="flex max-w-full items-center gap-2 overflow-hidden rounded-xl border border-vw-blue/30 bg-blue-50 px-4 py-3 text-sm">
                        <span className="truncate font-mono text-xs text-vw-navy">{vinUrl}</span>
                    </div>
                </div>
            )}
        </div>
    );
}

function PlateForm({ vin }: { vin?: Vin }) {
    return (
        <Form action="/vins" method="post">
            {({ errors, processing }) => (
                <>
                    <div className="w-full rounded-xl border border-vw-silver/40 bg-white p-5 shadow-xs">
                        <Field name="chassis_number" label="Chassis Number" placeholder="CC CCC CCC" vin={vin} />
                        <div className="mt-3">
                            <Field name="mcode_1" label="M-Plate" placeholder="MMM MMM MMM MMM MMM" vin={vin} />
                        </div>
                        <div className="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2 md:grid-cols-1 xl:grid-cols-2">
                            <Field name="paint_interior" label="Paint / Interior" placeholder="PPPPII" vin={vin} />
                            <Field name="mcode_2" label="M-Plate 2" placeholder="MMM MMM MMM MMM" vin={vin} />
                        </div>
                        <div className="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-4 md:grid-cols-2 xl:grid-cols-4">
                            <Field name="model_year" label="Model Year" placeholder="DD" vin={vin} />
                            <Field name="production_plan" label="Production Plant" placeholder="UUUU" vin={vin} />
                            <Field name="export_destination" label="Export Dest." placeholder="EE" vin={vin} />
                            <Field name="body_engine_model" label="Engine Model" placeholder="TTTT" vin={vin} />
                        </div>

                        {Object.keys(errors).length > 0 && (
                            <ul className="mt-3 space-y-1 rounded-lg border border-red-200 bg-red-50 p-3 text-sm text-red-600">
                                {Object.entries(errors).map(([field, message]) => (
                                    <li key={field}>{message}</li>
                                ))}
                            </ul>
                        )}
                    </div>

                    <div className="mt-3 flex justify-center">
                        <button
                            type="submit"
                            disabled={processing}
                            className="h-12 w-full rounded-lg bg-vw-navy px-6 font-semibold text-white shadow-xs transition-colors duration-150 hover:bg-vw-navy-mid focus:ring-2 focus:ring-vw-blue focus:ring-offset-2 focus:outline-hidden active:bg-vw-navy disabled:opacity-50 sm:w-auto lg:w-1/2 xl:w-1/3 2xl:w-1/4"
                        >
                            Decode VIN
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}

function Field({ name, label, placeholder, vin }: { name: keyof Vin; label: string; placeholder: string; vin?: Vin }) {
    return (
        <label className="flex h-full flex-col justify-end gap-1 text-sm font-medium text-gray-700">
            {label}
            <input
                name={name}
                placeholder={placeholder}
                defaultValue={vin?.[name] ?? ''}
                className="w-full rounded-md border border-vw-silver/60 px-3 py-2 font-mono text-gray-900 shadow-xs focus:border-vw-blue focus:ring-2 focus:ring-vw-blue/40 focus:outline-hidden"
            />
        </label>
    );
}

function Results({ results }: { results: DecodedVin }) {
    const details = results.model_details;

    return (
        <div className="mt-5 space-y-1 rounded-xl border border-vw-silver/40 bg-white p-5 shadow-xs">
            {results.model_year && (
                <Section title="Model Year">
                    <p className="font-medium text-vw-navy">{results.model_year}</p>
                </Section>
            )}

            {results.production_date && (
                <Section title="Production Date">
                    <p className="text-sm text-gray-800">{results.production_date}</p>
                </Section>
            )}

            <McodeList title="M-Code Plate 1" mcodes={results.mcodes_1} />
            <McodeList title="M-Code Plate 2" mcodes={results.mcodes_2} />

            {results.paint_codes.length > 0 && (
                <Section title="Paint Codes">
                    <CodeList
                        items={results.paint_codes.map((paint) => ({
                            ...paint,
                            code: paint.plate_code,
                            detail: paint.color_code,
                        }))}
                    />
                </Section>
            )}

            {results.interior_codes.length > 0 && (
                <Section title="Interior">
                    <CodeList
                        items={results.interior_codes.map((interior) => ({ ...interior, detail: interior.material }))}
                    />
                </Section>
            )}

            {results.destination && (
                <Section title="Export Destination">
                    <p className="text-sm text-gray-800">{results.destination}</p>
                </Section>
            )}

            {details && (
                <Section title="Model Details">
                    <ul className="w-full space-y-1 text-sm">
                        {[
                            details.model_description,
                            details.engine_spec,
                            details.transmission,
                            details.engine_code,
                            details.gearbox_code,
                            details.extras,
                        ]
                            .filter(Boolean)
                            .map((value, index) => (
                                <li key={index} className="border-b border-gray-100 py-1 text-gray-800">
                                    {value}
                                </li>
                            ))}
                    </ul>
                </Section>
            )}
        </div>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex flex-col items-center border-b border-gray-100 py-3">
            <h3 className="mb-2 text-xs font-semibold tracking-widest text-gray-400 uppercase">{title}</h3>
            {children}
        </div>
    );
}

function McodeList({ title, mcodes }: { title: string; mcodes: Mcode[] }) {
    if (mcodes.length === 0) return null;

    return (
        <Section title={title}>
            <ul className="w-full space-y-1 text-sm">
                {mcodes.map((mcode) => (
                    <li key={mcode.id} className="border-b border-gray-100 py-1 text-gray-800">
                        <span className="font-mono font-semibold text-vw-blue">
                            {String(mcode.code).padStart(3, '0')}
                        </span>{' '}
                        &mdash; {mcode.description}
                    </li>
                ))}
            </ul>
        </Section>
    );
}

function CodeList({ items }: { items: (CodeDetails & { code: string; detail: string | null })[] }) {
    return (
        <ul className="w-full space-y-1 text-sm">
            {items.map((item) => (
                <li key={item.id}>
                    <div className="border-b border-gray-100 py-1 text-gray-800">
                        <span className="font-mono font-semibold text-vw-blue">{item.code}</span> &mdash; {item.detail}
                    </div>
                    <div className="py-0.5 text-xs text-gray-500">DE: {item.german_name}</div>
                    <div className="py-0.5 text-xs text-gray-500">EN: {item.english_name}</div>
                </li>
            ))}
        </ul>
    );
}

function Introduction() {
    return (
        <section className="mt-5 rounded-xl border border-vw-silver/40 bg-white p-5 text-sm leading-relaxed text-gray-500 shadow-xs">
            <span className="font-semibold text-vw-navy">Volkswagen Type 2 M-Plate and VIN Decoder:</span> Essential
            identification tool for VW Buses from (1970–1979), detailing production codes, equipment, manufacturing
            dates, destination, specifications, and optional extras.
        </section>
    );
}
