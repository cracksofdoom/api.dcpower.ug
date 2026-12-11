CREATE TABLE gallery_entries (
    id UUID PRIMARY KEY,
    slug TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('installation', 'product', 'other')),
    title TEXT NOT NULL,
    summary TEXT,
    story TEXT,
    location TEXT,
    system_size TEXT,
    completed_on DATE,
    runs JSONB NOT NULL DEFAULT '[]'::jsonb,
    products JSONB NOT NULL DEFAULT '[]'::jsonb,
    media JSONB NOT NULL DEFAULT '[]'::jsonb,
    featured BOOLEAN NOT NULL DEFAULT FALSE,
    published BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT gallery_entries_slug_unique UNIQUE (slug)
);
CREATE INDEX gallery_entries_listing_idx
    ON gallery_entries (featured DESC, completed_on DESC NULLS LAST, created_at DESC);
