
float * FUN_6f5df1e0(float *param_1)

{
  float fVar1;
  float fVar2;
  undefined4 uVar3;
  int iVar4;
  int in_ECX;
  float *pfVar5;
  float *pfVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 local_24 [2];
  float local_1c;
  float local_18;
  int local_14;
  int local_10;
  float local_c;
  float local_8;
  
  local_10 = *(int *)(in_ECX + 0x30);
  if (local_10 == 0) {
    local_10 = FUN_6f038ae0();
  }
  FUN_6f471cd0(&local_1c);
  local_18 = local_1c;
  local_14 = *(undefined4 *)(in_ECX + 0x70);
  FUN_6f0529d0(&local_18);
  local_24[0] = *(undefined4 *)(in_ECX + 0x78);
  FUN_6f0527e0(local_24);
  local_14 = FUN_6f66ea60(0);
  uVar10 = 1;
  uVar9 = 1;
  uVar8 = 0;
  uVar7 = 1;
  uVar3 = FUN_6f61be20(1,0,1,1);
  FUN_6f46f440(uVar3,uVar7,uVar8,uVar9,uVar10);
  FUN_6f6718e0();
  FUN_6f671610();
  pfVar5 = (float *)&DAT_6fbec458;
  pfVar6 = (float *)&DAT_6fbec45c;
  if (local_14 == 0) {
    pfVar5 = (float *)&DAT_6fbec450;
    pfVar6 = (float *)&DAT_6fbec454;
  }
  fVar1 = *pfVar5;
  fVar2 = *pfVar6;
  if (local_8 == DAT_6fbb81d4) {
    local_8 = DAT_6fbec468;
    if (local_14 == 0) {
      local_8 = DAT_6fbec460;
    }
  }
  else {
    if (local_8 < fVar1) {
      local_8 = fVar1;
    }
    if (fVar2 < local_8) {
      local_8 = fVar2;
    }
  }
  local_18 = fVar1;
  if ((*(int *)(local_10 + 0x194) == 5) && ((*(uint *)(local_10 + 0x20) & 0x8000) != 0)) {
    uVar10 = 1;
    uVar9 = 1;
    uVar8 = 0;
    uVar7 = 0;
    uVar3 = FUN_6f3f8050(0,0,1,1);
    iVar4 = FUN_6f46f440(uVar3,uVar7,uVar8,uVar9,uVar10);
    if ((iVar4 != 0) && ((*(byte *)(iVar4 + 0x20) & 0x80) == 0)) {
      pfVar5 = &local_8;
      if (DAT_6fbeb5cc <= local_8) {
        pfVar5 = &DAT_6fbeb5cc;
      }
      local_8 = *pfVar5;
    }
  }
  if (local_c == DAT_6fbb81d4) {
    local_c = DAT_6fbec46c;
    if (local_14 == 0) {
      local_c = DAT_6fbec464;
    }
  }
  else {
    if (local_c < local_18) {
      local_c = fVar1;
    }
    if (fVar2 < local_c) {
      local_c = fVar2;
    }
  }
  if (*param_1 <= local_8 && local_8 != *param_1) {
    *param_1 = local_8;
  }
  if ((local_14 == 0) && ((*(uint *)(local_10 + 0x20) & 0x8000000) != 0)) {
    if (DAT_6fbeb5c8 < *param_1) {
      *param_1 = DAT_6fbeb5c8;
      return param_1;
    }
  }
  else if (local_c < *param_1) {
    *param_1 = local_c;
  }
  return param_1;
}

