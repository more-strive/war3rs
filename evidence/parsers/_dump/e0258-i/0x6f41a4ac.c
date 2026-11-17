
void FUN_6f41a3a0(float param_1)

{
  char cVar1;
  int iVar2;
  int *piVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 *puVar6;
  float *pfVar7;
  int *in_ECX;
  float local_28;
  int local_24;
  int local_20;
  float local_1c;
  float local_18;
  undefined4 local_14;
  int local_10;
  float local_c;
  float local_8;
  
  iVar2 = in_ECX[0xc];
  if (iVar2 == 0) {
    iVar2 = FUN_6f038ae0();
  }
  piVar3 = (int *)FUN_6f3fa8a0();
  iVar4 = (**(code **)(*in_ECX + 800))(piVar3);
  if (iVar4 == 0) {
    if (((in_ECX[8] & 0x100U) == 0) && (in_ECX[0x71] != 0)) {
      (**(code **)(*in_ECX + 0x340))(piVar3,0);
      return;
    }
    uVar5 = (**(code **)(*piVar3 + 0xb8))();
    iVar4 = FUN_6f03e3a0(&DAT_6fbe7270,uVar5,1);
    if ((iVar4 == 0) && (iVar4 = FUN_6f03bad0(0), iVar4 == 0)) {
      in_ECX[0x67] = in_ECX[0x67] + 1;
      if (9 < in_ECX[0x67]) {
        return;
      }
      FUN_6f674f80(0xd0171,piVar3,&DAT_6fbe7270,0);
      FUN_6f674c50(0xd0167,500);
      FUN_6f675070(5);
      *(uint *)(iVar2 + 0x5c) = *(uint *)(iVar2 + 0x5c) | 2;
      FUN_6f3d81f0();
      return;
    }
    in_ECX[0x67] = 0;
    in_ECX[8] = in_ECX[8] | 0x40000000;
    (**(code **)(*in_ECX + 0x340))(piVar3,0);
    iVar4 = FUN_6f46f440(0x41676c64,0,0,1,1);
    if (iVar4 != 0) {
      local_8 = DAT_6fbb81d4;
      local_c = *(float *)(iVar4 + 0x88);
      (**(code **)(in_ECX[0x81] + 0x18))(&local_1c);
      pfVar7 = &local_c;
      FUN_6f0528b0(&local_1c);
      FUN_6f0528b0(pfVar7);
      if (((local_1c <= DAT_6fbb81d4) || (DAT_6fbe7288 <= local_c)) || (local_18 <= DAT_6fbb81d4)) {
        (**(code **)in_ECX[0x88])(&DAT_6fbb81d4,1);
        piVar3 = (int *)&DAT_6fbb81d4;
      }
      else {
        local_20 = DAT_6fbb81d8;
        local_24 = in_ECX[0x87];
        FUN_6f0529d0(&local_20);
        FUN_6f0527e0(&param_1);
        local_10 = DAT_6fbb81d8;
        cVar1 = FUN_6f3d4070();
        if (cVar1 != '\0') {
          local_24 = DAT_6fbb81d8;
          local_20 = in_ECX[0x8b];
          FUN_6f0529d0(&local_24);
          param_1 = local_28;
          local_24 = in_ECX[0x89];
          FUN_6f0527e0(&local_28);
          puVar6 = (undefined4 *)FUN_6f0529d0(&local_20);
          local_14 = *puVar6;
          piVar3 = (int *)FUN_6f0529d0(&DAT_6fbb81d8);
          local_10 = *piVar3;
        }
        uVar5 = FUN_6f0528b0(&local_c);
        uVar5 = FUN_6f0527e0(uVar5);
        pfVar7 = (float *)FUN_6f052af0(uVar5);
        param_1 = *pfVar7;
        if (DAT_6fbe728c <= param_1) {
          pfVar7 = &DAT_6fbe7290;
          if (param_1 <= DAT_6fbe7290) {
            pfVar7 = &param_1;
          }
        }
        else {
          pfVar7 = &DAT_6fbe728c;
        }
        param_1 = *pfVar7;
        pfVar7 = (float *)FUN_6f0528b0(&DAT_6fbb81d8);
        local_8 = *pfVar7;
        if ((DAT_6fbe78e0 & 1) == 0) {
          DAT_6fbe78e0 = DAT_6fbe78e0 | 1;
          DAT_6fbe78dc = DAT_6fbb8294;
        }
        if ((DAT_6fbe78e0 & 2) == 0) {
          DAT_6fbe78e0 = DAT_6fbe78e0 | 2;
          DAT_6fbe78e4 = DAT_6fbb81d4;
        }
        pfVar7 = &DAT_6fbe78dc;
        if (local_8 <= DAT_6fbe78dc) {
          pfVar7 = &local_8;
        }
        DAT_6fbe78dc = *pfVar7;
        pfVar7 = &DAT_6fbe78e4;
        if (DAT_6fbe78e4 <= local_8) {
          pfVar7 = &local_8;
        }
        DAT_6fbe78e4 = *pfVar7;
        (**(code **)in_ECX[0x88])(&local_18,1);
        piVar3 = in_ECX + 0x87;
      }
      (**(code **)in_ECX[0x8a])(piVar3,1);
      iVar4 = in_ECX[0xc];
      if (iVar4 == 0) {
        iVar4 = FUN_6f038ae0();
      }
      if (*(int *)(iVar4 + 0x1ec) != 0) {
        param_1 = (float)in_ECX[0x87];
        local_28 = local_8;
        FUN_6f0528b0(&param_1);
        FUN_6f5de0a0(&local_24);
      }
      (**(code **)in_ECX[0x86])(&local_8,1);
      FUN_6f043700(&DAT_6fbe7288,0xffffffff,0,0,0);
      FUN_6f673ae0(0xd0032);
      FUN_6f5a9b80(iVar2);
      in_ECX[8] = in_ECX[8] | 0x8000;
      *(uint *)(iVar2 + 0x280) = *(uint *)(iVar2 + 0x280) | 0x80;
    }
  }
  return;
}

