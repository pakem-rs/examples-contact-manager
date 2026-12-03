@extends('layouts.app')

@section('content')
<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:16px;margin-bottom:24px;">
    <div class="card" style="padding:20px;">
        <div style="font-size:0.82rem;color:var(--muted);font-weight:600;">Total Kontak</div>
        <div style="font-size:1.9rem;font-weight:800;margin-top:4px;">{{ $total_count }}</div>
    </div>
    <div class="card" style="padding:20px;">
        <div style="font-size:0.82rem;color:var(--muted);font-weight:600;">Kontak Favorit</div>
        <div style="font-size:1.9rem;font-weight:800;margin-top:4px;color:#eab308;">{{ $favorite_count }}</div>
    </div>
    <div class="card" style="padding:20px;">
        <div style="font-size:0.82rem;color:var(--muted);font-weight:600;">Jejaring Kerja & Klien</div>
        <div style="font-size:1.9rem;font-weight:800;margin-top:4px;color:var(--primary);">{{ $work_count }}</div>
    </div>
</div>

<div class="card" style="padding:18px;margin-bottom:24px;">
    <form method="GET" action="/contacts" style="display:flex;flex-wrap:wrap;gap:12px;align-items:center;">
        <input class="input" type="text" name="q" value="{{ $search }}" placeholder="Cari nama, email, perusahaan, atau tag..." style="flex:1;min-width:220px;">
        <select class="select" name="category" style="width:170px;">
            <option value="Semua">Semua Kategori</option>
            <option value="Keluarga">Keluarga</option>
            <option value="Kerja">Kerja</option>
            <option value="Teman">Teman</option>
            <option value="Klien">Klien</option>
            <option value="Lainnya">Lainnya</option>
        </select>
        <label style="display:inline-flex;align-items:center;gap:6px;font-size:0.875rem;font-weight:500;cursor:pointer;">
            <input type="checkbox" name="favorite" value="1" @if($only_fav) checked @endif>
            Hanya Favorit
        </label>
        <button type="submit" class="btn btn-primary">Filter</button>
        <a href="/contacts" class="btn btn-outline">Reset</a>
    </form>
</div>

<div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(320px,1fr));gap:18px;">
    @foreach($contacts as $contact)
    <div class="card" style="padding:20px;display:flex;flex-direction:column;justify-content:space-between;gap:16px;border-top:4px solid {{ $contact.badge_color }};">
        <div>
            <div style="display:flex;align-items:center;gap:14px;margin-bottom:14px;">
                @if($contact.avatar != '')
                    <img src="{{ $contact.avatar }}" alt="{{ $contact.name }}" style="width:56px;height:56px;border-radius:14px;object-fit:cover;border:1px solid var(--border);">
                @else
                    <div style="width:56px;height:56px;border-radius:14px;background:{{ $contact.badge_color }};color:#fff;display:grid;place-items:center;font-weight:800;font-size:1.25rem;">
                        {{ $contact.name | uppercase }}
                    </div>
                @endif
                <div style="min-width:0;flex:1;">
                    <div style="display:flex;align-items:center;gap:6px;">
                        <h3 style="margin:0;font-size:1.05rem;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">{{ $contact.name }}</h3>
                        @if($contact.is_favorite == 1)
                            <span title="Favorit" style="color:#eab308;font-size:1rem;">★</span>
                        @endif
                    </div>
                    <div style="font-size:0.82rem;color:var(--muted);">{{ $contact.company }} &middot; {{ $contact.category }}</div>
                </div>
            </div>

            <div style="display:grid;gap:6px;font-size:0.86rem;color:#334155;">
                <div>📧 {{ $contact.email }}</div>
                <div>📱 {{ $contact.phone }}</div>
                @if($contact.birthday != '')
                    <div>🎂 {{ $contact.birthday }} ({{ $contact.gender }})</div>
                @else
                    <div>👤 {{ $contact.gender }}</div>
                @endif
                <div>⭐ Prioritas: <strong>{{ $contact.priority }}/5</strong></div>
            </div>

            @if($contact.tags != '')
                <div style="margin-top:10px;font-size:0.78rem;color:var(--primary);font-weight:600;">
                    🏷️ {{ $contact.tags }}
                </div>
            @endif

            @if($contact.notes != '')
                <p style="margin:10px 0 0;font-size:0.84rem;color:var(--muted);background:#f8fafc;padding:10px;border-radius:8px;">
                    {{ $contact.notes }}
                </p>
            @endif
        </div>

        <div style="display:flex;gap:8px;padding-top:12px;border-top:1px solid var(--border);">
            <a href="/contacts/{{ $contact.id }}/edit" class="btn btn-outline" style="flex:1;">Edit</a>
            <form method="POST" action="/contacts/{{ $contact.id }}/delete" style="margin:0;" onsubmit="return confirm('Hapus kontak ini?');">
                @csrf
                <button type="submit" class="btn btn-danger">Hapus</button>
            </form>
        </div>
    </div>
    @endforeach
</div>
@endsection
