import { Link } from '@inertiajs/react';

import PhoneLayout from '../../layouts/PhoneLayout';

interface Item {
    id: number;
    name: string;
    quantity: string | null;
    note: string | null;
    added_by: string;
}

interface Props {
    list: { id: number; name: string };
    items: Item[];
}

export default function Show({ list, items }: Props) {
    return (
        <PhoneLayout>
            <header className="flex flex-col gap-1 bg-emerald-900 px-5 pt-5 pb-5 text-white">
                <Link
                    href="/"
                    className="-ml-1 self-start rounded-lg px-1 py-1 text-sm text-emerald-100 active:bg-white/10"
                >
                    ‹ My lists
                </Link>
                <h1 className="truncate font-serif text-3xl">{list.name}</h1>
            </header>

            <main className="flex grow flex-col gap-6 px-5 py-6">
                {items.length === 0 ? (
                    <p className="rounded-xl border border-dashed border-stone-300 px-4 py-8 text-center text-stone-600">
                        Nothing on this list yet.
                    </p>
                ) : (
                    <ul className="flex flex-col gap-3">
                        {items.map((item) => (
                            <li key={item.id} className="rounded-xl border border-stone-200 bg-white px-4 py-3.5">
                                <div className="flex items-baseline justify-between gap-3">
                                    <p className="min-w-0 text-lg font-medium break-words">{item.name}</p>
                                    {item.quantity && (
                                        <span className="shrink-0 rounded-full bg-stone-100 px-2.5 py-1 text-sm font-medium text-stone-700">
                                            {item.quantity}
                                        </span>
                                    )}
                                </div>
                                {item.note && <p className="mt-0.5 break-words text-stone-600">{item.note}</p>}
                                <p className="mt-1 text-sm text-stone-500">Added by {item.added_by}</p>
                            </li>
                        ))}
                    </ul>
                )}
            </main>
        </PhoneLayout>
    );
}
