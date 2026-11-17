
void FUN_6f3eda10(int param_1)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  int in_ECX;
  int iVar4;
  uint uVar5;
  
  iVar4 = *(int *)(in_ECX + 0x1c4);
  if (iVar4 == 0) {
    return;
  }
  piVar1 = *(int **)(in_ECX + 0x30);
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  uVar5 = *(uint *)(in_ECX + 0x20) >> 8 & 1;
  if (uVar5 == 0) {
    FUN_6f6776c0(0x23);
    (**(code **)(*piVar1 + 0x8c))(4,0,1);
    if (param_1 == 0) goto LAB_6f3edb63;
    uVar2 = (**(code **)(*piVar1 + 0xec))();
    FUN_6f1c3330(uVar2);
    if ((*(byte *)(piVar1 + 0x17) & 4) != 0) {
      (**(code **)(*piVar1 + 0xec))();
      FUN_6f89cd40();
    }
    iVar4 = FUN_6f23db10(iVar4,1,1,1);
  }
  else {
    FUN_6f6776c0(0x24);
    (**(code **)(*piVar1 + 0x8c))(4,0,1);
    if (param_1 == 0) goto LAB_6f3edb63;
    uVar2 = (**(code **)(*piVar1 + 0xec))();
    iVar3 = FUN_6f8a1480();
    if (iVar3 != 0) {
      iVar4 = 1;
    }
    FUN_6f1c3330(uVar2);
    if ((*(byte *)(piVar1 + 0x17) & 4) != 0) {
      (**(code **)(*piVar1 + 0xec))();
      FUN_6f89cd40();
    }
    iVar4 = FUN_6f23db50(iVar4,1,1,1);
  }
  if ((0 < iVar4) && (iVar4 = FUN_6f1ccf10(piVar1), iVar4 != 0)) {
    FUN_6f3d8ae0(uVar5,0);
  }
LAB_6f3edb63:
  *(undefined4 *)(in_ECX + 0x1c4) = 0;
  FUN_6f3e4860();
  return;
}

