
void FUN_6f3ebef0(int *param_1)

{
  int *piVar1;
  bool bVar2;
  uint uVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  float *pfVar7;
  int *piVar8;
  int in_ECX;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined4 *puVar13;
  undefined1 local_58 [4];
  undefined4 *local_54;
  uint local_50;
  undefined4 local_4c;
  undefined4 local_48;
  undefined1 local_44 [4];
  undefined1 local_40 [4];
  int local_3c;
  undefined1 local_38 [4];
  undefined1 local_34 [4];
  undefined1 local_30 [4];
  undefined1 local_2c [4];
  int local_28;
  float local_24;
  float local_20;
  float local_1c;
  float local_18;
  float local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e61a8;
  local_10 = ExceptionList;
  uVar3 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  FUN_6f3f7410(local_30,*(undefined4 *)(in_ECX + 0x50));
  FUN_6f3f7470(local_40,*(undefined4 *)(in_ECX + 0x50));
  FUN_6f3f74d0(local_2c,*(undefined4 *)(in_ECX + 0x50));
  if ((param_1 != (int *)0x0) && (iVar4 = FUN_6f037350(uVar3), iVar4 != 0)) {
    iVar6 = 0;
    if (*(int *)(iVar4 + 0xc) == 0x2b61676c) {
      iVar6 = iVar4;
    }
    if (iVar6 != 0) {
      *(undefined4 *)(in_ECX + 0x138) = *(undefined4 *)(iVar6 + 0x14);
      *(undefined4 *)(in_ECX + 0x13c) = *(undefined4 *)(iVar6 + 0x18);
      goto LAB_6f3ebf97;
    }
  }
  *(undefined4 *)(in_ECX + 0x13c) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x138) = 0xffffffff;
LAB_6f3ebf97:
  iVar4 = *(int *)(in_ECX + 0x30);
  if (iVar4 == 0) {
    iVar4 = FUN_6f038ae0();
  }
  uVar12 = 1;
  uVar11 = 1;
  uVar10 = 0;
  uVar9 = 0;
  uVar5 = FUN_6f3f7fc0(0,0,1,1);
  local_24 = (float)FUN_6f46f440(uVar5,uVar9,uVar10,uVar11,uVar12);
  local_50 = (uint)(local_24 == 0.0);
  if (((local_24 == 0.0) ||
      ((*(uint *)((int)local_24 + 200) & *(uint *)((int)local_24 + 0xc4)) == 0xffffffff)) ||
     (iVar6 = FUN_6f044150(), iVar6 == 0)) {
    bVar2 = false;
  }
  else {
    bVar2 = true;
  }
  if ((local_24 == 0.0) || (local_28 = 1, bVar2)) {
    local_28 = 0;
  }
  if ((local_24 == 0.0) || (local_20 = 1.4013e-45, !bVar2)) {
    local_20 = 0.0;
  }
  local_3c = param_1[0xc];
  FUN_6f66a020();
  FUN_6f053b90();
  FUN_6f671380();
  FUN_6f053b90();
  FUN_6f0527e0(local_34);
  FUN_6f0527e0(local_38);
  FUN_6f677770();
  uVar5 = FUN_6f053b90();
  FUN_6f0527e0(uVar5);
  FUN_6f3f7530(local_44,*(undefined4 *)(in_ECX + 0x50));
  if (local_14 < DAT_6fbe7678) {
    local_14 = DAT_6fbe7678;
  }
  if (local_28 == 0) {
    if (local_20 == 0.0) {
      if (local_50 != 0) {
        FUN_6f668890();
        if ((DAT_6fbb81d4 < local_18) && (iVar6 = FUN_6f3fc580(1), iVar6 == 0)) {
          ExceptionList = local_10;
          return;
        }
        if ((DAT_6fbb81d4 < local_1c) && (iVar6 = FUN_6f3fc6d0(1), iVar6 == 0)) {
          ExceptionList = local_10;
          return;
        }
        local_24 = DAT_6fbe767c;
        local_20 = DAT_6fbe767c;
        if (DAT_6fbb81d4 < local_18) {
          pfVar7 = (float *)FUN_6f052af0(&local_18);
          local_24 = *pfVar7;
          FUN_6f23db10(0xffffffff,0,0,0);
          FUN_6f043700(&local_24,0xd01d0,in_ECX,1,0);
        }
        if (DAT_6fbb81d4 < local_1c) {
          pfVar7 = (float *)FUN_6f052af0(&local_1c);
          local_20 = *pfVar7;
          FUN_6f23db50(0xffffffff,0,0,0);
          FUN_6f043700(&local_20,0xd01d1,in_ECX,1,0);
        }
        if ((DAT_6fbe767c <= local_24) && (DAT_6fbe767c <= local_20)) {
          FUN_6f043700(&DAT_6fbe767c,0xd01c1,in_ECX,1,0);
        }
        pfVar7 = &local_14;
        puVar13 = &DAT_6fbb81d4;
        (**(code **)(*param_1 + 0x130))(local_58,pfVar7,&DAT_6fbb81d4);
        uVar5 = FUN_6f052af0(pfVar7);
        piVar8 = (int *)FUN_6f4007b0(&local_54,uVar5,puVar13);
        local_8 = 0;
        if (*piVar8 != 0) {
          piVar1 = (int *)(*piVar8 + 4);
          *piVar1 = *piVar1 + 1;
        }
        puVar13 = *(undefined4 **)(in_ECX + 0x1cc);
        if (puVar13 != (undefined4 *)0x0) {
          piVar1 = puVar13 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*puVar13)();
          }
        }
        *(int *)(in_ECX + 0x1cc) = *piVar8;
        local_8 = 0xffffffff;
        if (local_54 != (undefined4 *)0x0) {
          piVar8 = local_54 + 1;
          *piVar8 = *piVar8 + -1;
          if (*piVar8 == 0) {
            (**(code **)*local_54)();
          }
        }
      }
    }
    else {
      FUN_6f64e680();
      FUN_6f053b90();
      (*(code *)**(undefined4 **)(in_ECX + 0x150))(&local_3c,1);
      (*(code *)**(undefined4 **)(in_ECX + 0x158))(&local_18,1);
      (*(code *)**(undefined4 **)(in_ECX + 0x160))(&local_1c,1);
      (*(code *)**(undefined4 **)(in_ECX + 0x168))(local_44,1);
      *(uint *)(iVar4 + 0x280) = *(uint *)(iVar4 + 0x280) | 0x80;
      local_28 = *(int *)(in_ECX + 0x164);
      local_48 = *(undefined4 *)(in_ECX + 0x15c);
      local_4c = *(undefined4 *)(in_ECX + 0x154);
      local_50 = *(uint *)(in_ECX + 0x16c);
      FUN_6f3d8380(iVar4,&local_50,&local_4c,&local_48,&local_28);
      FUN_6f672880(in_ECX,1);
      FUN_6f043700(&DAT_6fbe767c,0xd01c1,in_ECX,1,0);
    }
  }
  else {
    local_3c = FUN_6f46f440(0x41426c64,1,0,1,1);
    if ((local_24 == 0.0) || (local_3c == 0)) {
      FUN_6f4196d0(0);
      ExceptionList = local_10;
      return;
    }
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x800000;
    *(uint *)(iVar4 + 0x20) = *(uint *)(iVar4 + 0x20) | 0x4000;
    *(uint *)(iVar4 + 0x280) = *(uint *)(iVar4 + 0x280) | 0x80;
    FUN_6f471800();
    FUN_6f3e4fb0(local_3c);
    FUN_6f043700(&DAT_6fbe767c,0xd01c1,in_ECX,1,0);
    FUN_6f672880(in_ECX,1);
  }
  FUN_6f635580(in_ECX,1);
  FUN_6f6355e0(in_ECX,1);
  FUN_6f418ee0(iVar4,&DAT_6fbb81d4,&DAT_6fbb81d4);
  ExceptionList = local_10;
  return;
}

