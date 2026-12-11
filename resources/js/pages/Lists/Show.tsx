import { Form, Link, router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import Button from '../../components/Button';
import ItemCard from '../../components/ItemCard';
import type { Item } from '../../components/ItemCard';
import LiveStatus from '../../components/LiveStatus';
import SharePanel from '../../components/SharePanel';
import TextField from '../../components/TextField';
import PhoneLayout from '../../layouts/PhoneLayout';

interface Props {
    list: { id: number; name: string };
    items: Item[];
    bought: Item[];
    members: string[];
    join_url: string;
}

export default function Show({ list, items, bought, members, join_url }: Props) {
    const me = usePage().props.auth.user?.id;
    const nameInput = useRef<HTMLInputElement>(null);
    const [sharing, setSharing] = useState(false);
    const [clearing, setClearing] = useState(false);

    function invite() {
        setSharing(true);
        window.scrollTo({ top: 0, behavior: 'smooth' });
    }

    function clearBought() {
        router.delete(`/lists/${list.id}/bought-items`, {
            preserveScroll: true,
            onBefore: () => window.confirm('Remove all bought items from this list?'),
            onStart: () => setClearing(true),
            onFinish: () => setClearing(false),
        });
    }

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

            <LiveStatus />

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
                                autoCapitalize="sentences"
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
                                    autoCapitalize="none"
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
                    {items.length > 0 ? (
                        <ul className="flex flex-col gap-3">
                            {items.map((item) => (
                                <ItemCard key={item.id} listId={list.id} item={item} me={me} />
                            ))}
                        </ul>
                    ) : bought.length > 0 ? (
                        <div className="rounded-xl border border-dashed border-emerald-700/40 bg-emerald-50 px-4 py-7 text-center">
                            <p className="font-serif text-2xl text-emerald-950">All bought</p>
                            <p className="mt-1 text-stone-700">Everything on this list is ticked off.</p>
                        </div>
                    ) : (
                        <div className="rounded-xl border border-dashed border-stone-300 px-4 py-7 text-center">
                            <p className="font-serif text-2xl">Nothing to buy yet</p>
                            <p className="mt-1 text-stone-600">Add the first item above.</p>
                            {members.length === 1 && !sharing && (
                                <button
                                    type="button"
                                    onClick={invite}
                                    className="mt-3 rounded-lg px-3 py-2 font-medium text-emerald-800 underline underline-offset-4 active:bg-emerald-50"
                                >
                                    Invite your household
                                </button>
                            )}
                        </div>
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
                            <button
                                type="button"
                                onClick={clearBought}
                                disabled={clearing}
                                className="rounded-lg px-2 py-1.5 text-sm font-medium text-red-800 underline underline-offset-4 active:bg-red-50 disabled:opacity-60"
                            >
                                {clearing ? 'Clearing…' : 'Clear bought'}
                            </button>
                        </div>
                        <ul className="flex flex-col gap-3">
                            {bought.map((item) => (
                                <ItemCard key={item.id} listId={list.id} item={item} me={me} />
                            ))}
                        </ul>
                    </section>
                )}
            </main>
        </PhoneLayout>
    );
}
