import { Form, Link } from '@inertiajs/react';
import { useRef } from 'react';

import Button from '../../components/Button';
import TextField from '../../components/TextField';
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
    const nameInput = useRef<HTMLInputElement>(null);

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
