
void FUN_6f24bee0(int param_1)

{
  uint uVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  undefined4 uVar4;
  
  FUN_6f271ab0(*(undefined1 *)(in_ECX + 0x30),0);
  FUN_6f2735e0(0);
  if (*(int *)(in_ECX + 0x270) == 1) {
    iVar2 = FUN_6f039860();
    if (iVar2 == 3) {
      FUN_6f039900(param_1);
      if (param_1 != 0) {
        *(undefined4 *)(in_ECX + 0x270) = 2;
      }
      if (*(int *)(in_ECX + 0x268) == 0) {
        if (((param_1 == 0) || (param_1 == 1)) || (param_1 == 2)) {
          uVar1 = *(uint *)(in_ECX + 0x25c);
          uVar4 = 0;
          uVar3 = FUN_6f23e570(0);
          FUN_6f30f7f0(uVar1 & 0xffffffbf,uVar3,uVar4);
        }
        FUN_6f043700(&DAT_6fbb81d4,7,in_ECX,0,0);
        return;
      }
      if (param_1 == 0) {
        FUN_6f244f90();
      }
      else if (param_1 == 1) {
        FUN_6f242050();
        return;
      }
    }
  }
  else {
    iVar2 = FUN_6f039860();
    if ((iVar2 != 0) && (iVar2 = FUN_6f039860(), iVar2 != 0)) {
      FUN_6f24cf30(0);
      return;
    }
  }
  return;
}

