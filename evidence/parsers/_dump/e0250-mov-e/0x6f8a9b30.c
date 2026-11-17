
float * FUN_6f8a9b30(float *param_1)

{
  int *piVar1;
  bool bVar2;
  undefined4 uVar3;
  int iVar4;
  float *pfVar5;
  float in_ECX;
  int *piVar6;
  int *piVar7;
  undefined *puVar8;
  undefined *puVar9;
  float local_24;
  float local_20;
  undefined4 *local_1c;
  int *local_18;
  float local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f9423f0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if ((*(byte *)((int)in_ECX + 0x6c) & 2) != 0) {
    (**(code **)(*(int *)((int)in_ECX + 0x44) + 0x18))(&DAT_6fbb8270);
    *param_1 = DAT_6fbb8270;
    ExceptionList = local_10;
    return param_1;
  }
  local_14 = DAT_6fbb8294;
  local_24 = in_ECX;
  if ((*(uint *)((int)in_ECX + 0xb0) & *(uint *)((int)in_ECX + 0xac)) == 0xffffffff) {
    uVar3 = 0;
  }
  else {
    uVar3 = FUN_6f044150(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  FUN_6f597800(uVar3);
  local_8 = 0;
  if ((local_18 != (int *)0x0) && (iVar4 = FUN_6f038ae0(), iVar4 != 0)) {
    bVar2 = true;
    do {
      if ((*(int *)(iVar4 + 0x1ec) != 0) && ((*(byte *)(iVar4 + 0x5c) & 0x10) == 0)) {
        if ((*(uint *)(iVar4 + 0x1a0) & *(uint *)(iVar4 + 0x19c)) == 0xffffffff) {
          uVar3 = 0;
        }
        else {
          uVar3 = FUN_6f044150();
        }
        FUN_6f1fdc00(uVar3);
        local_8._0_1_ = 1;
        if ((local_1c == (undefined4 *)0x0) || (local_1c[9] != 0xd004b)) {
          FUN_6f5df1e0(&local_20);
          if (local_20 < local_14) {
            local_14 = local_20;
          }
          iVar4 = FUN_6f46f440(0x4164726f,1,0,1,1);
          if (iVar4 == 0) {
            bVar2 = false;
          }
          local_8 = (uint)local_8._1_3_ << 8;
          if (local_1c == (undefined4 *)0x0) goto LAB_6f8a9c88;
        }
        else {
          local_8 = (uint)local_8._1_3_ << 8;
        }
        piVar7 = local_1c + 1;
        *piVar7 = *piVar7 + -1;
        if (*piVar7 == 0) {
          (**(code **)*local_1c)();
        }
      }
LAB_6f8a9c88:
      if ((local_18[10] & local_18[9]) == 0xffffffff) {
        piVar7 = (int *)0x0;
LAB_6f8a9ccd:
        piVar6 = (int *)0x0;
      }
      else {
        piVar6 = (int *)FUN_6f044150();
        piVar7 = piVar6;
        if (piVar6 == (int *)0x0) goto LAB_6f8a9ccd;
        FUN_6f6675d0();
        (**(code **)(*piVar6 + 0x1c))();
        iVar4 = FUN_6f02fbf0();
        if (iVar4 == 0) goto LAB_6f8a9ccd;
      }
      if (local_18 != piVar6) {
        if (local_18 != (int *)0x0) {
          piVar1 = local_18 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*local_18)();
          }
        }
        local_18 = piVar6;
        if ((piVar6 != (int *)0x0) && (piVar7 != (int *)0x0)) {
          piVar7[1] = piVar7[1] + 1;
        }
      }
    } while ((local_18 != (int *)0x0) && (iVar4 = FUN_6f038ae0(), iVar4 != 0));
    in_ECX = local_24;
    if ((((!bVar2) &&
         (((*(uint *)((int)local_24 + 0x118) & *(uint *)((int)local_24 + 0x114)) == 0xffffffff ||
          (iVar4 = FUN_6f044150(), iVar4 == 0)))) &&
        (((*(uint *)((int)in_ECX + 0x124) & *(uint *)((int)in_ECX + 0x120)) == 0xffffffff ||
         (iVar4 = FUN_6f044150(), iVar4 == 0)))) &&
       (*(int *)((int)in_ECX + 0xcc) + *(int *)((int)in_ECX + 0xc4) < *(int *)((int)in_ECX + 0xbc)))
    {
      local_24 = *(float *)((int)in_ECX + 0xfc);
      local_20 = *(float *)((int)in_ECX + 0xd4);
      pfVar5 = (float *)FUN_6f0528b0(&local_24);
      local_24 = ABS(*pfVar5);
      if (local_24 < DAT_6fb59398) {
        local_24 = *(float *)((int)in_ECX + 0x104);
        local_20 = *(float *)((int)in_ECX + 0xdc);
        pfVar5 = (float *)FUN_6f0528b0(&local_24);
        local_24 = ABS(*pfVar5);
        if (local_24 < DAT_6fb59398) goto LAB_6f8a9e15;
      }
      puVar9 = &DAT_6fbf1940;
      puVar8 = &DAT_6fbf193c;
      FUN_6f053b90(&DAT_6fbf193c,&DAT_6fbf1940);
      FUN_6f0527e0(puVar8);
      uVar3 = FUN_6f0529d0(puVar9);
      pfVar5 = (float *)FUN_6f0527e0(uVar3);
      local_14 = *pfVar5;
    }
  }
LAB_6f8a9e15:
  (**(code **)(*(int *)((int)in_ECX + 0x44) + 0x18))(&local_14);
  local_8 = 0xffffffff;
  *param_1 = local_14;
  if (local_18 != (int *)0x0) {
    piVar7 = local_18 + 1;
    *piVar7 = *piVar7 + -1;
    if (*piVar7 == 0) {
      (**(code **)*local_18)();
    }
  }
  ExceptionList = local_10;
  return param_1;
}

