
void FUN_6f41b380(int param_1)

{
  bool bVar1;
  int *piVar2;
  int *piVar3;
  uint uVar4;
  int iVar5;
  int *in_ECX;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined *puVar11;
  undefined4 uVar12;
  undefined4 *puVar13;
  undefined4 uVar14;
  undefined4 *puVar15;
  undefined4 uVar16;
  undefined4 uVar17;
  undefined4 uVar18;
  undefined4 local_8;
  
  piVar2 = (int *)in_ECX[0xc];
  local_8 = *(undefined4 *)(*(int *)(param_1 + 0xc) + 0x38);
  param_1 = *(undefined4 *)(*(int *)(param_1 + 0xc) + 0x40);
  if (piVar2 == (int *)0x0) {
    piVar2 = (int *)FUN_6f038ae0();
  }
  FUN_6f358ad0();
  if ((piVar2[0x68] & piVar2[0x67]) != 0xffffffff) {
    piVar3 = (int *)FUN_6f044150();
    iVar5 = DAT_6fbe4238;
    if (piVar3 != (int *)0x0) {
      uVar4 = (**(code **)(*piVar3 + 100))();
      if (uVar4 == *(ushort *)(iVar5 + 0x28)) {
        bVar1 = true;
        goto LAB_6f41b3ec;
      }
    }
  }
  bVar1 = false;
LAB_6f41b3ec:
  uVar17 = 1;
  puVar15 = &param_1;
  puVar13 = &local_8;
  puVar11 = &DAT_6fbe76c8;
  (**(code **)(*piVar2 + 0xb8))(&DAT_6fbe76c8,puVar13,puVar15,1);
  iVar5 = FUN_6f03e260(puVar11,puVar13,puVar15,uVar17);
  if (iVar5 == 0) {
    if (bVar1) {
      FUN_6f3589e0(0);
      return;
    }
  }
  else {
    uVar18 = 0;
    uVar16 = 0;
    uVar14 = 0;
    uVar12 = 0;
    uVar10 = 0;
    uVar9 = 0;
    uVar8 = 1;
    uVar7 = 1;
    uVar6 = 0;
    uVar17 = (**(code **)(*piVar2 + 0xec))(0,1,1,0,0,0,0,0,0);
    iVar5 = FUN_6f651920(&param_1,1,0,piVar2,uVar17,uVar6,uVar7,uVar8,uVar9,uVar10,uVar12,uVar14,
                         uVar16,uVar18);
    if (iVar5 == 0x45) {
      if (in_ECX[0x34] < 10) {
        in_ECX[0x34] = in_ECX[0x34] + 1;
        FUN_6f6747f0(0xd0167);
        piVar2[0x17] = piVar2[0x17] | 2;
        return;
      }
      iVar5 = 0x44;
    }
    in_ECX[0x34] = 0;
    if (iVar5 == 0) {
      (**(code **)(*piVar2 + 0x180))(&local_8,&param_1,0,1,0xffffffff,0,0,0,0xffffffff,0);
      (**(code **)(*in_ECX + 0x338))();
      FUN_6f3db260();
    }
    else if (bVar1) {
      FUN_6f3589e0(0);
      return;
    }
  }
  return;
}

