
void FUN_6f0351a0(void)

{
  uint uVar1;
  float fVar2;
  int iVar3;
  int in_ECX;
  
  uVar1 = *(uint *)(in_ECX + 0x20);
  fVar2 = *(float *)(in_ECX + 0x40);
  while ((1 < uVar1 && (*(float *)(*(int *)(*(int *)(in_ECX + 0x10) + 4) + 4) <= fVar2))) {
    iVar3 = FUN_6f0321e0();
    *(undefined4 *)(in_ECX + 0x40) = *(undefined4 *)(iVar3 + 4);
    *(uint *)(iVar3 + 0x10) = *(uint *)(iVar3 + 0x10) & 0xfffdffff;
    FUN_6f037190();
    uVar1 = *(uint *)(in_ECX + 0x20);
  }
  *(float *)(in_ECX + 0x40) = fVar2;
  return;
}

