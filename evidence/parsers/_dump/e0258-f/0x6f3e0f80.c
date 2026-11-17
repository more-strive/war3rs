
int FUN_6f3e0f80(void)

{
  int *piVar1;
  int *piVar2;
  int iVar3;
  int iVar4;
  int in_ECX;
  
  if (*(int *)(in_ECX + 0x1c4) == 0) {
    return 0xdd;
  }
  piVar1 = (int *)FUN_6f667a80();
  if (piVar1 != (int *)0x0) {
    piVar2 = *(int **)(in_ECX + 0x30);
    if (piVar2 == (int *)0x0) {
      piVar2 = (int *)FUN_6f038ae0();
    }
    iVar3 = (**(code **)(*piVar2 + 0xec))();
    iVar4 = (**(code **)(*piVar1 + 0xec))();
    if (iVar4 == iVar3) {
      if ((*(uint *)(in_ECX + 0x20) & 0x100) != 0) {
        iVar3 = FUN_6f6525f0();
        return (-(uint)(iVar3 != 0) & 0xffffff23) + 0xdd;
      }
      iVar3 = FUN_6f6525d0();
      return (-(uint)(iVar3 != 0) & 0xffffff23) + 0xdd;
    }
  }
  return 0xdd;
}

