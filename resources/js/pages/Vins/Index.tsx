import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Paginator, Vin } from '@/types/models';

interface Props {
    vins: Paginator<Vin>;
}

const columns = [
    { label: 'Chassis No.', className: '' },
    { label: 'Prod. Date', className: 'hidden sm:table-cell' },
    { label: 'Model', className: 'hidden md:table-cell' },
    { label: 'Paint', className: 'hidden md:table-cell' },
    { label: 'M-Code 1', className: 'hidden lg:table-cell' },
    { label: 'M-Code 2', className: 'hidden lg:table-cell' },
    { label: 'Plant', className: 'hidden xl:table-cell' },
    { label: 'Export', className: 'hidden xl:table-cell' },
];

export default function Index({ vins }: Props) {
    return (
        <AppLayout>
            <div className="container mx-auto px-4 py-10">
                <div className="mb-6">
                    <h1 className="text-2xl font-bold tracking-tight text-vw-navy">VIN Registry</h1>
                    <p className="mt-1 text-sm text-gray-500">Decoded VW T2 chassis records &mdash; 1970&ndash;1979</p>
                </div>

                <div className="overflow-hidden rounded-xl border border-vw-silver/40 bg-white shadow-xs">
                    <div className="overflow-x-auto">
                        <table className="min-w-full text-left text-sm">
                            <thead className="bg-vw-navy text-white">
                                <tr>
                                    {columns.map((column) => (
                                        <th
                                            key={column.label}
                                            scope="col"
                                            className={`px-4 py-3 font-semibold whitespace-nowrap ${column.className}`}
                                        >
                                            {column.label}
                                        </th>
                                    ))}
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-gray-100">
                                {vins.data.map((vin) => (
                                    <VinRow key={vin.id} vin={vin} />
                                ))}
                            </tbody>
                        </table>
                    </div>
                </div>

                <Pagination vins={vins} />
            </div>
        </AppLayout>
    );
}

function VinRow({ vin }: { vin: Vin }) {
    const cell = 'px-4 py-3 whitespace-nowrap';

    return (
        <tr className="transition-colors duration-100 odd:bg-white even:bg-gray-50 hover:bg-blue-50">
            <td className={cell}>
                <Link
                    href={`/vin/${vin.chassis_number.replaceAll(' ', '')}`}
                    prefetch
                    className="font-mono font-semibold text-vw-navy transition-colors duration-150 hover:text-vw-blue"
                >
                    {vin.chassis_number}
                </Link>
            </td>
            <td className={`${cell} hidden text-gray-600 sm:table-cell`}>{vin.model_year}</td>
            <td className={`${cell} hidden text-gray-800 md:table-cell`}>{vin.body_engine_model}</td>
            <td className={`${cell} hidden text-gray-600 md:table-cell`}>{vin.paint_interior}</td>
            <td className={`${cell} hidden font-mono text-xs text-gray-500 lg:table-cell`}>{vin.mcode_1}</td>
            <td className={`${cell} hidden font-mono text-xs text-gray-500 lg:table-cell`}>{vin.mcode_2}</td>
            <td className={`${cell} hidden text-gray-500 xl:table-cell`}>{vin.production_plan}</td>
            <td className={`${cell} hidden text-gray-500 xl:table-cell`}>{vin.export_destination}</td>
        </tr>
    );
}

function Pagination({ vins }: Props) {
    if (!vins.prev_page_url && !vins.next_page_url) return null;

    const button = 'flex h-10 items-center justify-center bg-vw-navy px-4 text-base font-medium text-white';

    return (
        <div className="mt-5 flex flex-col items-center">
            <span className="text-sm text-gray-600">
                Showing <span className="font-semibold">{vins.from}</span> to{' '}
                <span className="font-semibold">{vins.to}</span> of <span className="font-semibold">{vins.total}</span>{' '}
                Entries
            </span>
            <div className="mt-2 inline-flex">
                {vins.prev_page_url ? (
                    <Link
                        href={vins.prev_page_url}
                        preserveScroll
                        className={`${button} rounded-s hover:bg-vw-navy-mid`}
                    >
                        Prev
                    </Link>
                ) : (
                    <span className={`${button} rounded-s opacity-50`}>Prev</span>
                )}
                {vins.next_page_url ? (
                    <Link
                        href={vins.next_page_url}
                        preserveScroll
                        className={`${button} rounded-e border-s border-white/20 hover:bg-vw-navy-mid`}
                    >
                        Next
                    </Link>
                ) : (
                    <span className={`${button} rounded-e border-s border-white/20 opacity-50`}>Next</span>
                )}
            </div>
        </div>
    );
}
