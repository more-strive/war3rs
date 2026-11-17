
undefined4 FUN_6f41bbc0(uint param_1)

{
  undefined4 uVar1;
  int iVar2;
  int *piVar3;
  uint uVar4;
  uint uVar5;
  int in_ECX;
  
  uVar1 = FUN_6f41bb60(param_1);
  iVar2 = FUN_6f6ace60();
  if (((iVar2 == 0) && (iVar2 = FUN_6f63bb40(), iVar2 == 0)) && (iVar2 = FUN_6f66ec30(), iVar2 == 0)
     ) {
    return uVar1;
  }
  piVar3 = *(int **)(in_ECX + 0x30);
  if (piVar3 == (int *)0x0) {
    piVar3 = (int *)FUN_6f038ae0();
  }
  FUN_6f668890();
  iVar2 = FUN_6f6ace60();
  if (iVar2 == 0) {
    iVar2 = FUN_6f66ec30();
    if (iVar2 == 0) {
      return uVar1;
    }
    if (0x19 < (param_1 >> 0x18) - 0x41) {
      return uVar1;
    }
    iVar2 = FUN_6f24d580(param_1,0xb);
    if ((iVar2 != 0) && (iVar2 = FUN_6f24d580(0x4845524f,0xb), iVar2 != 0)) {
      return 1;
    }
  }
  else {
    (**(code **)(*piVar3 + 0xec))();
    uVar4 = FUN_6f6ac3c0();
    uVar5 = FUN_6f6ad2e0();
    if (uVar4 < uVar5) {
      iVar2 = FUN_6f248ab0(param_1,2,1);
      if (iVar2 != 0) {
        uVar1 = 0;
      }
      return uVar1;
    }
  }
  return 0;
}

