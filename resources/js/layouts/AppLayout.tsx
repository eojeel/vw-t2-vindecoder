import { Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

const links = [
    { href: '/', label: 'Decoder' },
    { href: '/vins', label: 'VIN List' },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-screen flex-col">
            <Nav />

            <main className="flex-1 pt-16">{children}</main>

            <footer className="mt-8 border-t border-vw-silver/40 bg-white py-6">
                <div className="container mx-auto px-4 text-center">
                    <p className="text-xs tracking-widest text-gray-400 uppercase">
                        &copy; Joe Lee {new Date().getFullYear()}. All rights reserved.
                    </p>
                </div>
            </footer>
        </div>
    );
}

function Nav() {
    const [open, setOpen] = useState(false);

    return (
        <nav className="fixed inset-x-0 top-0 z-50 bg-vw-navy shadow-md">
            <div className="container mx-auto px-4">
                <div className="flex h-16 items-center justify-between">
                    <Link href="/" className="group flex items-center gap-3">
                        <div className="flex size-9 items-center justify-center rounded-lg bg-white/10 ring-1 ring-white/20 transition-all duration-200 group-hover:ring-white/40">
                            <svg
                                xmlns="http://www.w3.org/2000/svg"
                                className="size-5 text-vw-blue"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="1.75"
                                strokeLinecap="round"
                                strokeLinejoin="round"
                            >
                                <path d="M5 17H3a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h13l4 4v4a2 2 0 0 1-2 2h-1" />
                                <circle cx="7" cy="17" r="2" />
                                <circle cx="17" cy="17" r="2" />
                                <path d="M9 11V8m3 3V8m3 3V8" />
                            </svg>
                        </div>
                        <div className="leading-tight">
                            <div className="text-sm font-bold tracking-tight text-white">
                                Vintage <span className="text-vw-blue">VW</span>
                            </div>
                            <div className="text-xs tracking-widest text-white/40 uppercase">Decoder</div>
                        </div>
                    </Link>

                    <div className="hidden items-center gap-1 md:flex">
                        {links.map((link) => (
                            <Link
                                key={link.href}
                                href={link.href}
                                className="rounded-md px-3 py-1.5 text-sm font-medium text-white/70 transition-colors duration-150 hover:bg-white/10 hover:text-white"
                            >
                                {link.label}
                            </Link>
                        ))}
                    </div>

                    <button
                        type="button"
                        aria-label="Toggle menu"
                        onClick={() => setOpen(!open)}
                        className="flex size-9 items-center justify-center rounded-md text-white/70 transition-colors duration-150 hover:bg-white/10 hover:text-white md:hidden"
                    >
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            className="size-5"
                            fill="none"
                            viewBox="0 0 24 24"
                            stroke="currentColor"
                            strokeWidth="2"
                        >
                            <path
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                d={open ? 'M6 18L18 6M6 6l12 12' : 'M4 6h16M4 12h16M4 18h16'}
                            />
                        </svg>
                    </button>
                </div>

                {open && (
                    <div className="space-y-1 border-t border-white/10 py-3 md:hidden">
                        {links.map((link) => (
                            <Link
                                key={link.href}
                                href={link.href}
                                onClick={() => setOpen(false)}
                                className="block rounded-md px-3 py-2 text-sm font-medium text-white/70 transition-colors duration-150 hover:bg-white/10 hover:text-white"
                            >
                                {link.label}
                            </Link>
                        ))}
                    </div>
                )}
            </div>
        </nav>
    );
}
