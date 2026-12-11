export default function Brand({ tagline }: { tagline: string }) {
    return (
        <header className="flex flex-col gap-1">
            <p className="font-serif text-4xl text-emerald-900">Bazar List</p>
            <p className="text-stone-600">{tagline}</p>
        </header>
    );
}
