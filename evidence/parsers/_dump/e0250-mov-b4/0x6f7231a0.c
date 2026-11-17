
uint FUN_6f7231a0(float *param_1)

{
  ushort uVar1;
  int in_ECX;
  uint uVar2;
  uint uVar3;
  float fVar4;
  
  fVar4 = (*param_1 - *(float *)(in_ECX + 200)) * 0.0078125 + 0.5;
  uVar1 = (ushort)((uint)fVar4 >> 0x10);
  uVar3 = (uint)(short)(((ushort)((int)(ABS(fVar4) + 65536.0) >> 7) & 0x7fff ^ uVar1 >> 0xf) +
                       ((short)uVar1 >> 0xf));
  fVar4 = (param_1[1] - *(float *)(in_ECX + 0xc4)) * 0.0078125 + 0.5;
  uVar1 = (ushort)((uint)fVar4 >> 0x10);
  if ((uVar3 <= *(uint *)(in_ECX + 0xb4)) &&
     (uVar2 = (uint)(short)(((ushort)((int)(ABS(fVar4) + 65536.0) >> 7) & 0x7fff ^ uVar1 >> 0xf) +
                           ((short)uVar1 >> 0xf)), uVar2 <= *(uint *)(in_ECX + 0xb8))) {
    return *(uint *)(*(int *)(in_ECX + 0xe4) + 4 +
                    ((*(uint *)(in_ECX + 0xb4) + 1) * uVar2 + uVar3) * 0x1c) & 0x3ffff;
  }
  return 0xffffffff;
}

