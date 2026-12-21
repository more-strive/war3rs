//! 存档内容层·存档档级读写、分块上限与会话档读取（E-0119/E-0160；2026-12-11 自 `content.rs` 外移；
//! `super::X` 随下沉一层改 `super::super::X`）。

use super::*;

// ---------------------------------------------------------------------------
// 存档档级串接（容器层复用）
// ---------------------------------------------------------------------------

/// 写侧分块上限（E-0119 未决③：kind=载荷长低 16 位——载荷 >0xFFFF 读侧
/// 不可自档恢复；写侧按 ≤0xFFFF 分块）。
pub const CHUNK_MAX_PAYLOAD: usize = 0xFFFF;

/// 内容→存档档（encode → stored zlib 流 → [`WriteSession`] 分块写；块头
/// 校验对承载 crc32(载荷) 双槽——被哈希域已定案 E-0092 增补结论②〔crc1=
/// 块头 8B〔+4 槽清零参与〕/crc2=载荷〔len=[src+0xC]〕〕，本模型行为面
/// crc1 与定案域不符·按真域勘正待后续写码刀，读侧仍不校验）。
///
/// 版本门：会话开启实参族=[`super::super::DEFLATE_OPEN_PARAMS`]（zlib "1.1.4"
/// 版本门，`Z_VERSION_ERROR=-6`）——[`WriteSession::open`] 契约单一源。
pub fn write_savegame(content: &SavegameContent) -> WriteSession {
    let wire = encode_savegame(content);
    let z = zlib_store_stream(&wire, 4096);
    let mut session = WriteSession::open();
    for chunk in z.chunks(CHUNK_MAX_PAYLOAD) {
        let crc = crc32(chunk);
        session
            .write_chunk(chunk, [crc, crc])
            .expect("新开写会话门恒开——块写不失败（模型不变量）");
    }
    session
}

/// 存档档→内容（[`super::super::read_save_archive`] → [`decode_savegame`]）。
///
/// `expected_len`=期望内容字节数（**调用方供给**——槽 12 param_2 avail_out
/// 语义；档内自描述长度域未证=E-0119 未决⑤）。
pub fn read_savegame(
    file: &[u8],
    expected_len: usize,
) -> Result<(SaveArchiveRead, SavegameContent), SavegameError> {
    let archive = super::super::read_save_archive(file, expected_len)?;
    let content = decode_savegame(&archive.inflated)?;
    Ok((archive, content))
}

/// 读会话对象透明透出（槽 12 形态回填校验面）。
pub fn read_session_of(archive: &SaveArchiveRead) -> &ReadSession {
    &archive.session
}

/// RFC1950 stored 块流精确展开长度预扫描（写侧 [`zlib_store_stream`] 形对合；
/// 非存储块（btype!=0）返 `None`＝真 deflate 档不可自扫——显式 None，不猜长度）。
///
/// 单源注记：原为 `glue::sp_meta` 私有件（LMLOAD-SAVEDGAME-W 2026-12-11 迁入
/// 读侧——读档局装载链 [`read_savegame_auto_len`] 与 `LoadSaved` 列表元数据
/// （`sp_meta::extract_w3z_metadata`）同一探测，两消费方共用本件）。
pub fn stored_zlib_uncompressed_len(payload: &[u8]) -> Option<usize> {
    if payload.len() < 6 {
        return None;
    }
    let cmf = payload[0];
    let flg = payload[1];
    if (cmf & 0x0f) != 8 || (((cmf as u16) << 8 | flg as u16) % 31) != 0 || (flg & 0x20) != 0 {
        return None;
    }
    let mut pos = 2usize;
    let mut total = 0usize;
    loop {
        let hdr = *payload.get(pos)?;
        pos += 1;
        let bfinal = (hdr & 1) != 0;
        let btype = (hdr >> 1) & 0x3;
        if btype != 0 {
            return None;
        }
        let len = u16::from_le_bytes(payload.get(pos..pos + 2)?.try_into().ok()?) as usize;
        let nlen = u16::from_le_bytes(payload.get(pos + 2..pos + 4)?.try_into().ok()?);
        if (len as u16) != !nlen {
            return None;
        }
        pos += 4;
        if pos.checked_add(len)? > payload.len() {
            return None;
        }
        pos += len;
        total = total.checked_add(len)?;
        if bfinal {
            break;
        }
    }
    (pos + 4 <= payload.len()).then_some(total)
}

/// 自动探测展开长度并读档（槽 12 param_2 avail_out=调用方供给语义的写侧形
/// 对合承载：档内自描述长度域未证＝E-0119 未决⑤，产品以写侧 stored 形扫描
/// 兜底；真 deflate 档扫描 `None`→`SavegameError::Container(Inflate)` 显式
/// 失败，不猜长度）。调用方＝读档局装载链与 `LoadSaved` 列表元数据两面。
pub fn read_savegame_auto_len(
    file: &[u8],
) -> Result<(SaveArchiveRead, SavegameContent), SavegameError> {
    let mut stream = ChunkStream::new(file);
    let mut payload = Vec::new();
    while let Some((_hdr, chunk)) = stream.next_chunk()? {
        payload.extend_from_slice(chunk);
    }
    let expected_len = stored_zlib_uncompressed_len(&payload).ok_or_else(|| {
        SavegameError::Container(SaveReadError::Inflate(
            "stored-zlib 长度探测失败（非存储块流——真 deflate 档自描述长度域未证，\
             E-0119 未决⑤；调用 read_savegame 显式供长）"
                .into(),
        ))
    })?;
    read_savegame(file, expected_len)
}

/// 首块头（结构检面）。
pub fn first_header_of(archive: &SaveArchiveRead) -> Option<ChunkHeader> {
    archive.blocks.first().copied()
}
