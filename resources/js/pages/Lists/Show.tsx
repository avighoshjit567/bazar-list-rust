import { Form, Link } from '@inertiajs/react';
import { useRef, useState } from 'react';

import Button from '../../components/Button';
import SharePanel from '../../components/SharePanel';
import TextField from '../../components/TextField';
import PhoneLayout from '../../layouts/PhoneLayout';

interface Item {
    id: number;
    name: string;
    quantity: string | null;
    note: string | null;
    added_by: string;
    bought_by: string | null;
    bought_at: string | null;
}

interface Props {
    list: { id: number; name: string };
    items: Item[];
    bought: Item[];
    members: string[];
    join_url: string;
}

const boughtTime = new Intl.DateTimeFormat(undefined, {
    day: 'numeric',
    month: 'short',
    hour: 'numeric',
    minute: '2-digit',
});

export default function Show({ list, items, bought, members, join_url }: Props) {
    const nameInput = useRef<HTMLInputElement>(null);
    const [sharing, setSharing] = useState(false);

    return (
        <PhoneLayout>
            <header className="flex items-end justify-between gap-4 bg-emerald-900 px-5 pt-5 pb-5 text-white">
                <div className="flex min-w-0 flex-col gap-1">
                    <Link
                        href="/"
                        className="-ml-1 self-start rounded-lg px-1 py-1 text-sm text-emerald-100 active:bg-white/10"
                    >
                        ‹ My lists
                    </Link>
                    <h1 className="truncate font-serif text-3xl">{list.name}</h1>
                </div>
                <button
                    type="button"
                    aria-expanded={sharing}
                    onClick={() => setSharing(!sharing)}
                    className="shrink-0 rounded-lg border border-white/30 px-3 py-2 text-sm font-medium active:bg-white/10"
                >
                    {sharing ? 'Close' : 'Share'}
                </button>
            </header>

            {sharing && <SharePanel listName={list.name} joinUrl={join_url} members={members} />}

            <main className="flex grow flex-col gap-6 px-5 py-6">
                <Form
                    action={`/lists/${list.id}/items`}
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    onSuccess={() => nameInput.current?.focus()}
                    className="flex flex-col gap-3 rounded-2xl border border-stone-200 bg-white p-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                ref={nameInput}
                                label="Item"
                                name="name"
                                placeholder="Rice"
                                maxLength={100}
                                required
                                autoComplete="off"
                                enterKeyHint="done"
                                error={errors.name}
                            />
                            <div className="flex gap-3">
                                <TextField
                                    wrapperClassName="w-28 shrink-0"
                                    label="Quantity"
                                    name="quantity"
                                    placeholder="5 kg"
                                    maxLength={30}
                                    autoComplete="off"
                                    error={errors.quantity}
                                />
                                <TextField
                                    wrapperClassName="min-w-0 grow"
                                    label="Note"
                                    name="note"
                                    placeholder="Optional"
                                    maxLength={200}
                                    autoComplete="off"
                                    error={errors.note}
                                />
                            </div>
                            <Button type="submit" disabled={processing}>
                                {processing ? 'Adding…' : 'Add item'}
                            </Button>
                        </>
                    )}
                </Form>

                <section aria-labelledby="to-buy-heading" className="flex flex-col gap-3">
                    <h2 id="to-buy-heading" className="text-sm font-semibold tracking-wide text-stone-500 uppercase">
                        To buy ({items.length})
                    </h2>
                    {items.length === 0 ? (
                        <p className="rounded-xl border border-dashed border-stone-300 px-4 py-8 text-center text-stone-600">
                            {bought.length === 0 ? 'Nothing on this list yet.' : 'Everything is bought.'}
                        </p>
                    ) : (
                        <ul className="flex flex-col gap-3">
                            {items.map((item) => (
                                <li
                                    key={item.id}
                                    className="flex items-start gap-1 rounded-xl border border-stone-200 bg-white py-2 pr-4 pl-1"
                                >
                                    <Link
                                        href={`/lists/${list.id}/items/${item.id}/bought`}
                                        method="post"
                                        as="button"
                                        preserveScroll
                                        aria-label={`Mark ${item.name} as bought`}
                                        className="flex size-11 shrink-0 items-center justify-center rounded-full active:bg-stone-100"
                                    >
                                        <span className="size-6 rounded-full border-2 border-stone-400" />
                                    </Link>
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
                                        <p className="mt-1 text-sm text-stone-500">Added by {item.added_by}</p>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                {bought.length > 0 && (
                    <section aria-labelledby="bought-heading" className="flex flex-col gap-3">
                        <div className="flex items-center justify-between gap-3">
                            <h2
                                id="bought-heading"
                                className="text-sm font-semibold tracking-wide text-stone-500 uppercase"
                            >
                                Bought ({bought.length})
                            </h2>
                            <Link
                                href={`/lists/${list.id}/bought-items`}
                                method="delete"
                                as="button"
                                preserveScroll
                                onBefore={() => window.confirm('Remove all bought items from this list?')}
                                className="rounded-lg px-2 py-1.5 text-sm font-medium text-red-800 underline underline-offset-4 active:bg-red-50"
                            >
                                Clear bought
                            </Link>
                        </div>
                        <ul className="flex flex-col gap-3">
                            {bought.map((item) => (
                                <li
                                    key={item.id}
                                    className="flex items-start gap-1 rounded-xl border border-stone-200 bg-stone-100 py-2 pr-4 pl-1"
                                >
                                    <Link
                                        href={`/lists/${list.id}/items/${item.id}/bought`}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        aria-label={`Mark ${item.name} as not bought`}
                                        className="flex size-11 shrink-0 items-center justify-center rounded-full active:bg-stone-200"
                                    >
                                        <span className="flex size-6 items-center justify-center rounded-full bg-emerald-800 text-sm font-bold text-white">
                                            ✓
                                        </span>
                                    </Link>
                                    <div className="min-w-0 grow py-1.5">
                                        <div className="flex items-baseline justify-between gap-3">
                                            <p className="min-w-0 text-lg break-words text-stone-500 line-through">
                                                {item.name}
                                            </p>
                                            {item.quantity && (
                                                <span className="shrink-0 text-sm text-stone-500">{item.quantity}</span>
                                            )}
                                        </div>
                                        <p className="mt-0.5 text-sm text-stone-600">
                                            Bought by {item.bought_by ?? 'a former member'}
                                            {item.bought_at && ` · ${boughtTime.format(new Date(item.bought_at))}`}
                                        </p>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </main>
        </PhoneLayout>
    );
}
