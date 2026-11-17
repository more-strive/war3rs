
void FUN_6f037190(void)

{
  int iVar1;
  int in_ECX;
  
  if ((~*(ushort *)(in_ECX + 0x12) & 1) != 0) {
    (**(code **)(**(int **)(in_ECX + 0x18) + 0x48))();
    if (((*(uint *)(in_ECX + 0x10) & 1) != 0) && ((~(*(uint *)(in_ECX + 0x10) >> 0x10) & 1) != 0)) {
      FUN_6f036530(in_ECX);
      return;
    }
  }
  iVar1 = *(int *)(in_ECX + 0xc);
  *(undefined4 *)(in_ECX + -4) = *(undefined4 *)(iVar1 + 0x38);
  *(int *)(iVar1 + 0x3c) = *(int *)(iVar1 + 0x3c) + -1;
  *(undefined4 **)(iVar1 + 0x38) = (undefined4 *)(in_ECX + -4);
  return;
}

