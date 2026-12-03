@extends('layouts.app')

@section('content')
<div style="max-width:780px;margin:0 auto;">
    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:18px;">
        <div>
            <h1 style="margin:0;font-size:1.5rem;font-weight:800;">
                @if($is_edit) Edit Kontak @else Tambah Kontak Baru @endif
            </h1>
            <p style="margin:4px 0 0;color:var(--muted);font-size:0.9rem;">Lengkapi informasi kontak termasuk foto profil/avatar.</p>
        </div>
        <a href="/contacts" class="btn btn-outline">← Kembali</a>
    </div>

    <div class="card" style="padding:28px;">
        <form method="POST"
              action="{{ $form_action }}"
              enctype="multipart/form-data"
              style="display:grid;gap:20px;">
            @csrf

            <!-- Upload Image + Preview -->
            <div style="display:flex;align-items:center;gap:18px;padding:16px;background:#f8fafc;border:1px dashed #cbd5e1;border-radius:14px;">
                <img id="avatarPreview"
                     src="{{ $avatar_preview }}"
                     alt="Preview Avatar"
                     style="width:72px;height:72px;border-radius:16px;object-fit:cover;border:2px solid #fff;box-shadow:0 2px 6px rgba(0,0,0,0.08);">
                <div style="flex:1;">
                    <label class="label" for="avatar">Foto Profil / Avatar (Image Upload, maks 2MB)</label>
                    <input id="avatar" type="file" name="avatar" accept="image/*" onchange="previewAvatar(event)">
                </div>
            </div>

            <!-- Text & Email -->
            <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;">
                <div>
                    <label class="label" for="name">Nama Lengkap *</label>
                    <input class="input" id="name" type="text" name="name" value="{{ $contact.name }}" required placeholder="Contoh: Raka Pradipta">
                </div>
                <div>
                    <label class="label" for="email">Alamat Email *</label>
                    <input class="input" id="email" type="email" name="email" value="{{ $contact.email }}" required placeholder="raka@pakem.my.id">
                </div>
            </div>

            <!-- Tel & Text -->
            <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;">
                <div>
                    <label class="label" for="phone">Nomor Telepon / WhatsApp</label>
                    <input class="input" id="phone" type="tel" name="phone" value="{{ $contact.phone }}" placeholder="+62 812-3456-7890">
                </div>
                <div>
                    <label class="label" for="company">Perusahaan / Instansi</label>
                    <input class="input" id="company" type="text" name="company" value="{{ $contact.company }}" placeholder="Studio Canting Digital">
                </div>
            </div>

            <!-- Select & Date -->
            <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;">
                <div>
                    <label class="label" for="category">Kategori Kontak (Select)</label>
                    <select class="select" id="category" name="category">
                        <option value="Kerja" @if($contact.category == 'Kerja') selected @endif>Kerja</option>
                        <option value="Klien" @if($contact.category == 'Klien') selected @endif>Klien</option>
                        <option value="Keluarga" @if($contact.category == 'Keluarga') selected @endif>Keluarga</option>
                        <option value="Teman" @if($contact.category == 'Teman') selected @endif>Teman</option>
                        <option value="Lainnya" @if($contact.category == 'Lainnya') selected @endif>Lainnya</option>
                    </select>
                </div>
                <div>
                    <label class="label" for="birthday">Tanggal Lahir (Date)</label>
                    <input class="input" id="birthday" type="date" name="birthday" value="{{ $contact.birthday }}">
                </div>
            </div>

            <!-- Radio & Color & Range -->
            <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:16px;align-items:start;">
                <div>
                    <span class="label">Jenis Kelamin (Radio)</span>
                    <div style="display:flex;gap:14px;padding-top:6px;">
                        <label style="display:flex;align-items:center;gap:6px;font-size:0.9rem;">
                            <input type="radio" name="gender" value="Laki-laki" @if($contact.gender == 'Laki-laki') checked @endif> Laki-laki
                        </label>
                        <label style="display:flex;align-items:center;gap:6px;font-size:0.9rem;">
                            <input type="radio" name="gender" value="Perempuan" @if($contact.gender == 'Perempuan') checked @endif> Perempuan
                        </label>
                        <label style="display:flex;align-items:center;gap:6px;font-size:0.9rem;">
                            <input type="radio" name="gender" value="Lainnya" @if($contact.gender == 'Lainnya') checked @endif> Lainnya
                        </label>
                    </div>
                </div>
                <div>
                    <label class="label" for="priority">Skala Prioritas (Range: <span id="prioVal">{{ $contact.priority }}</span>/5)</label>
                    <input id="priority" type="range" name="priority" min="1" max="5" value="{{ $contact.priority }}"
                           oninput="document.getElementById('prioVal').textContent=this.value" style="width:100%;">
                </div>
                <div>
                    <label class="label" for="badge_color">Warna Aksen Kartu (Color)</label>
                    <input id="badge_color" type="color" name="badge_color" value="{{ $contact.badge_color }}" style="width:100%;height:40px;border:1px solid var(--border);border-radius:8px;padding:2px;">
                </div>
            </div>

            <!-- Tags & Checkbox -->
            <div style="display:grid;grid-template-columns:2fr 1fr;gap:16px;align-items:end;">
                <div>
                    <label class="label" for="tags">Label / Tags (pisahkan koma)</label>
                    <input class="input" id="tags" type="text" name="tags" value="{{ $contact.tags }}" placeholder="rust, partner, pekalongan">
                </div>
                <label style="display:flex;align-items:center;gap:8px;padding:10px 12px;border:1px solid var(--border);border-radius:10px;cursor:pointer;font-size:0.9rem;font-weight:600;">
                    <input type="checkbox" name="is_favorite" value="1" @if($contact.is_favorite == 1) checked @endif>
                    ★ Tandai Favorit
                </label>
            </div>

            <!-- Textarea -->
            <div>
                <label class="label" for="notes">Catatan Tambahan (Textarea)</label>
                <textarea class="textarea" id="notes" name="notes" rows="3" placeholder="Catatan pertemuan, proyek, atau preferensi komunikasi...">{{ $contact.notes }}</textarea>
            </div>

            <div style="display:flex;justify-content:flex-end;gap:10px;padding-top:8px;">
                <a href="/contacts" class="btn btn-outline">Batal</a>
                <button type="submit" class="btn btn-primary">
                    @if($is_edit) Simpan Perubahan @else Simpan Kontak @endif
                </button>
            </div>
        </form>
    </div>
</div>

<script>
function previewAvatar(event) {
    const file = event.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = function(e) {
        document.getElementById('avatarPreview').src = e.target.result;
    };
    reader.readAsDataURL(file);
}
</script>
@endsection
