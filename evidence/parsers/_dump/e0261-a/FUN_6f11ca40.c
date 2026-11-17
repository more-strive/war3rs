
void FUN_6f11ca40(int param_1)

{
  byte bVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 *puVar4;
  undefined4 *puVar5;
  int in_ECX;
  float *pfVar6;
  uint uVar7;
  float *pfVar8;
  undefined1 local_6c [8];
  undefined1 local_64 [4];
  undefined1 local_60 [4];
  undefined4 local_5c;
  undefined4 local_58 [12];
  undefined1 local_28 [4];
  undefined1 local_24 [4];
  float local_20 [3];
  float local_14;
  float local_10;
  float *local_c;
  float local_8;
  
  iVar2 = FUN_6f11da70();
  if (iVar2 == 0) {
    local_14 = *(float *)(*(int *)(in_ECX + 0x14) + 0xc0);
    if (DAT_6fbb81d4 < local_14) {
      *(float *)(in_ECX + 0x18) = DAT_6fbb81d4;
      *(float *)(in_ECX + 0x1c) = DAT_6fbb81d4;
      FUN_6f11b320();
      return;
    }
    bVar1 = *(byte *)(in_ECX + 0x22);
    local_c = (float *)(&DAT_6fbc6900 + (bVar1 & 0xf) * 0x14);
    FUN_6f11c6f0();
    FUN_6f052af0(&DAT_6fbc6900 + (bVar1 & 0xf) * 0x14);
    uVar3 = FUN_6f10d790(local_20);
    FUN_6f03ebf0(local_6c,uVar3);
    pfVar6 = local_c;
    FUN_6f11d0b0(*(undefined4 *)(in_ECX + 0x14),local_c,*(uint *)(in_ECX + 0x20) >> 0x14 & 0xff,
                 *(uint *)(in_ECX + 0x20) >> 0x1c);
    FUN_6f11bcc0();
    if (*(int *)(param_1 + 0x1c) != 0) {
      uVar7 = 0;
      do {
        uVar3 = FUN_6f10d790(local_28);
        FUN_6f03ebf0(local_64,uVar3);
        puVar4 = (undefined4 *)FUN_6f0528b0(local_60);
        puVar5 = (undefined4 *)FUN_6f0528b0(local_64);
        local_5c = *puVar5;
        local_58[0] = *puVar4;
        uVar3 = FUN_6f0527e0(local_58);
        FUN_6f0527e0(&local_5c);
        FUN_6f0529d0(uVar3);
        FUN_6f054290();
        if (local_8 < DAT_6fb59398) {
          puVar4 = (undefined4 *)FUN_6f1b3cd0();
          local_5c = *puVar4;
          local_58[0] = puVar4[1];
          uVar3 = FUN_6f0527e0(local_58);
          FUN_6f0527e0(&local_5c);
          FUN_6f0529d0(uVar3);
          FUN_6f054290();
          local_8 = local_20[0];
        }
        pfVar6 = local_c;
        if (local_8 < *local_c) {
          uVar3 = FUN_6f0527e0(local_24);
          FUN_6f0528b0(uVar3);
          pfVar8 = &local_14;
          FUN_6f0527e0(pfVar8);
          uVar3 = FUN_6f0527e0(pfVar8);
          FUN_6f10c3c0(uVar3);
          puVar4 = (undefined4 *)FUN_6f0529d0(&local_5c);
          *(undefined4 *)(in_ECX + 0x18) = *puVar4;
          puVar4 = (undefined4 *)FUN_6f0529d0(local_58);
          *(undefined4 *)(in_ECX + 0x1c) = *puVar4;
        }
        uVar7 = uVar7 + 1;
      } while (uVar7 < *(uint *)(param_1 + 0x1c));
    }
    uVar3 = FUN_6f0527e0(in_ECX + 0x1c);
    FUN_6f0527e0((float *)(in_ECX + 0x18));
    FUN_6f0529d0(uVar3);
    FUN_6f054290();
    FUN_6f0527e0(pfVar6 + 4);
    if (local_10 < pfVar6[1]) {
      *(float *)(in_ECX + 0x18) = DAT_6fbb81d4;
      *(float *)(in_ECX + 0x1c) = DAT_6fbb81d4;
      FUN_6f11b320();
      return;
    }
    if (pfVar6[2] <= local_10 && local_10 != pfVar6[2]) {
      local_10 = pfVar6[2];
    }
    FUN_6f10c3c0(&local_10);
  }
  return;
}

