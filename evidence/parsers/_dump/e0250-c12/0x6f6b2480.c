
void FUN_6f6b2480(void)

{
  float *pfVar1;
  undefined4 uVar2;
  int *piVar3;
  int iVar4;
  undefined8 *puVar5;
  undefined4 *puVar6;
  int *in_ECX;
  float10 fVar7;
  undefined4 uVar8;
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined8 local_30;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  float local_1c;
  undefined1 local_18 [4];
  int local_14;
  float local_10;
  float local_c;
  undefined4 local_8;
  
  local_14 = FUN_6f6b4aa0();
  if (local_14 != 0) {
    FUN_6f6b1500(&local_10,local_14,&DAT_6fbb81d8);
    piVar3 = in_ECX + 0x2d;
    *piVar3 = *piVar3 + -1;
    if (*piVar3 != 0) {
      local_8 = DAT_6fbb81d4;
      local_c = (float)in_ECX[0x31];
      pfVar1 = (float *)FUN_6f0528b0(&local_8);
      local_c = ABS(*pfVar1);
      if (DAT_6fb59398 <= local_c) {
        local_c = (float)in_ECX[0x31];
        local_8 = DAT_6fbb81d8;
        FUN_6f0528b0(&local_c);
        puVar6 = (undefined4 *)in_ECX[0x10];
        uVar8 = 1;
        uVar2 = FUN_6f0527e0(&local_10);
        (*(code *)*puVar6)(uVar2,uVar8);
        local_10 = (float)in_ECX[0x11];
        pfVar1 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
        local_10 = ABS(*pfVar1);
        if (local_10 < DAT_6fb59398) {
          (**(code **)(*in_ECX + 0xa8))();
          return;
        }
      }
      uVar2 = FUN_6f667a80();
      piVar3 = (int *)FUN_6f6b36a0(uVar2);
      if (piVar3 == (int *)0x0) {
        (**(code **)(*in_ECX + 0xa8))();
        return;
      }
      FUN_6f6b12e0();
      FUN_6f6b8b20(piVar3);
      uVar2 = (**(code **)(*piVar3 + 0xb8))();
      FUN_6f6b6fb0(piVar3);
      if ((in_ECX[0xc] & in_ECX[0xb]) == 0xffffffff) {
        iVar4 = 0;
      }
      else {
        iVar4 = FUN_6f044150();
      }
      local_28 = 0;
      local_30 = 0;
      if (iVar4 == 0) {
        puVar5 = (undefined8 *)(**(code **)(*in_ECX + 0xa0))(&local_3c);
      }
      else {
        puVar5 = (undefined8 *)FUN_6f66edb0(&local_3c);
      }
      local_30 = *puVar5;
      local_28 = *(undefined4 *)(puVar5 + 1);
      puVar6 = &local_3c;
      (**(code **)(*piVar3 + 0xb8))(puVar6);
      FUN_6f03b720(puVar6);
      local_24 = local_3c;
      local_20 = local_38;
      local_1c = (float)local_34;
      local_34 = 0;
      fVar7 = (float10)(**(code **)(*piVar3 + 0xe4))(&local_3c,0xffffffff,0,0);
      local_1c = (float)fVar7;
      uVar8 = (**(code **)(*piVar3 + 0x118))(local_18);
      puVar6 = (undefined4 *)FUN_6f0529d0(uVar8);
      local_1c = (float)*puVar6;
      uVar8 = 0;
      if ((*(byte *)(in_ECX + 8) & 8) != 0) {
        uVar8 = uVar2;
      }
      FUN_6f6b6700(&local_28,&local_24,uVar8);
      return;
    }
  }
  (**(code **)(*in_ECX + 0xa8))();
  return;
}

