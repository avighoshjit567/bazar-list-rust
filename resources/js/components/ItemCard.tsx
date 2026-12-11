import { router } from '@inertiajs/react';
import { useState } from 'react';

import Spinner from './Spinner';

export interface Item {
    id: number;
    name: string;
    quantity: string | null;
    note: string | null;
    added_by: string;
    added_by_id: number;
    bought_by: string | null;
    bought_by_id: number | null;
    bought_at: string | null;
}

interface Props {
    listId: number;
    item: Item;
    me: number | undefined;
}

const boughtTime = new Intl.DateTimeFormat(undefined, {
    day: 'numeric',
    month: 'short',
    hour: 'numeric',
    minute: '2-digit',
});

export default function ItemCard({ listId, item, me }: Props) {
    const [saving, setSaving] = useState(false);
    const isBought = item.bought_at !== null;
    const url = `/lists/${listId}/items/${item.id}/bought`;

    function toggle() {
        const options = {
            preserveScroll: true,
            onStart: () => setSaving(true),
            onFinish: () => setSaving(false),
        };

        if (isBought) {
            router.delete(url, options);
        } else {
            router.post(url, undefined, options);
        }
    }

    return (
        <li
            aria-busy={saving}
            className={`flex items-start gap-1 rounded-xl border border-stone-200 py-2 pr-4 pl-1 transition-opacity motion-safe:animate-arrive ${isBought ? 'bg-stone-100' : 'bg-white'} ${saving ? 'opacity-60' : ''}`}
        >
            <button
                type="button"
                onClick={toggle}
                disabled={saving}
                aria-label={isBought ? `Mark ${item.name} as not bought` : `Mark ${item.name} as bought`}
                className="flex size-11 shrink-0 items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-emerald-700/40 active:bg-stone-200"
            >
                {saving ? (
                    <Spinner className="text-emerald-800" />
                ) : isBought ? (
                    <span className="flex size-6 items-center justify-center rounded-full bg-emerald-800 text-sm font-bold text-white">
                        ✓
                    </span>
                ) : (
                    <span className="size-6 rounded-full border-2 border-stone-400" />
                )}
            </button>

            {isBought ? (
                <div className="min-w-0 grow py-1.5">
                    <div className="flex items-baseline justify-between gap-3">
                        <p className="min-w-0 text-lg break-words text-stone-500 line-through">{item.name}</p>
                        {item.quantity && <span className="shrink-0 text-sm text-stone-500">{item.quantity}</span>}
                    </div>
                    <p className="mt-0.5 text-sm text-stone-600">
                        Bought by {item.bought_by_id === me ? 'you' : (item.bought_by ?? 'a former member')}
                        {item.bought_at && ` · ${boughtTime.format(new Date(item.bought_at))}`}
                    </p>
                </div>
            ) : (
                <div className="min-w-0 grow py-1.5">
                    <div className="flex items-baseline justify-between gap-3">
                        <p className="min-w-0 text-lg font-medium break-words">{item.name}</p>
                        {item.quantity && (
                            <span className="shrink-0 rounded-full bg-stone-100 px-2.5 py-1 text-sm font-medium text-stone-700">
                                {item.quantity}
                            </span>
                        )}
                    </div>
                    {item.note && <p className="mt-0.5 break-words text-stone-600">{item.note}</p>}
                    <p className="mt-1 text-sm text-stone-500">
                        Added by {item.added_by_id === me ? 'you' : item.added_by}
                    </p>
                </div>
            )}
        </li>
    );
}
